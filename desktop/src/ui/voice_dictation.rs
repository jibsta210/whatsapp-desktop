//! Local voice dictation powered by NVIDIA NeMo Parakeet TDT 0.6B v2 (int8)
//! via `sherpa-rs` (`sherpa-onnx`), reusing the exact model already installed
//! by Paseo at `~/.paseo/models/local-speech/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8`.
//!
//! Architecture:
//! - Audio is captured as raw 16 kHz mono s16le PCM via `ffmpeg -f pulse`
//!   (respecting the user's configured `AppSettings::audio_input`).
//! - On stop, the PCM file + child handle are handed off to a persistent
//!   background worker thread so neither `child.wait()` nor ONNX inference ever
//!   blocks the GTK main loop.
//! - The Parakeet recognizer is lazily initialized on first use and kept warm
//!   in memory so subsequent dictations transcribe in ~100–300 ms.

use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, mpsc};

use sherpa_rs::transducer::{TransducerConfig, TransducerRecognizer};

const SAMPLE_RATE: u32 = 16_000;

enum WorkerMsg {
    Preload,
    Unload,
    Transcribe {
        child: Option<Child>,
        pcm_path: PathBuf,
        reply_tx: async_channel::Sender<Result<String, String>>,
    },
}

static WORKER_TX: OnceLock<mpsc::Sender<WorkerMsg>> = OnceLock::new();
static WANT_LOADED: AtomicBool = AtomicBool::new(false);

/// Locate the Parakeet TDT 0.6B v2 int8 model directory.
pub fn find_model_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("WHATSAPP_STT_MODEL_DIR") {
        let p = PathBuf::from(custom);
        if is_valid_model_dir(&p) {
            return Some(p);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let paseo_dir = PathBuf::from(home)
            .join(".paseo/models/local-speech/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8");
        if is_valid_model_dir(&paseo_dir) {
            return Some(paseo_dir);
        }
    }
    None
}

fn is_valid_model_dir(dir: &Path) -> bool {
    dir.join("encoder.int8.onnx").is_file()
        && dir.join("decoder.int8.onnx").is_file()
        && dir.join("joiner.int8.onnx").is_file()
        && dir.join("tokens.txt").is_file()
}

fn worker_tx() -> &'static mpsc::Sender<WorkerMsg> {
    WORKER_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<WorkerMsg>();
        let _ = std::thread::Builder::new()
            .name("voice-dictation".into())
            .spawn(move || worker_loop(rx));
        tx
    })
}

/// Pre-warm the Parakeet ONNX model in the background while WhatsApp is
/// focused so dictation transcribes in ~250–400ms.
pub fn preload() {
    if find_model_dir().is_some() {
        WANT_LOADED.store(true, Ordering::Release);
        let _ = worker_tx().send(WorkerMsg::Preload);
    }
}

/// Unload the Parakeet ONNX model when WhatsApp is unfocused to release
/// ~1.5 GB of RAM back to the OS.
pub fn unload() {
    WANT_LOADED.store(false, Ordering::Release);
    if let Some(tx) = WORKER_TX.get() {
        let _ = tx.send(WorkerMsg::Unload);
    }
}

fn load_recognizer() -> Result<TransducerRecognizer, String> {
    let dir = find_model_dir().ok_or_else(|| {
        "Parakeet model not found at ~/.paseo/models/local-speech/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8"
            .to_string()
    })?;

    let threads = std::thread::available_parallelism()
        .map(|n| (n.get() / 2).clamp(4, 8) as i32)
        .unwrap_or(6);

    log::info!(
        "voice-dictation: loading Parakeet TDT 0.6B v2 from {} ({threads} threads)",
        dir.display()
    );
    let started = std::time::Instant::now();
    let config = TransducerConfig {
        encoder: dir.join("encoder.int8.onnx").to_string_lossy().into_owned(),
        decoder: dir.join("decoder.int8.onnx").to_string_lossy().into_owned(),
        joiner: dir.join("joiner.int8.onnx").to_string_lossy().into_owned(),
        tokens: dir.join("tokens.txt").to_string_lossy().into_owned(),
        model_type: "nemo_transducer".to_string(),
        num_threads: threads,
        sample_rate: SAMPLE_RATE as i32,
        feature_dim: 80,
        decoding_method: "greedy_search".to_string(),
        ..Default::default()
    };
    let rec = TransducerRecognizer::new(config)
        .map_err(|e| format!("Failed to load Parakeet recognizer: {e}"))?;
    log::info!(
        "voice-dictation: Parakeet loaded in {:.0}ms",
        started.elapsed().as_millis()
    );
    Ok(rec)
}

fn worker_loop(rx: mpsc::Receiver<WorkerMsg>) {
    let mut recognizer: Option<TransducerRecognizer> = None;

    while let Ok(msg) = rx.recv() {
        match msg {
            WorkerMsg::Preload => {
                if !WANT_LOADED.load(Ordering::Acquire) {
                    continue;
                }
                if recognizer.is_none() {
                    match load_recognizer() {
                        Ok(rec) => {
                            // If the window lost focus while loading, drop immediately.
                            if WANT_LOADED.load(Ordering::Acquire) {
                                recognizer = Some(rec);
                            } else {
                                drop(rec);
                                #[cfg(target_os = "linux")]
                                unsafe {
                                    libc::malloc_trim(0);
                                }
                                log::info!("voice-dictation: dropped Parakeet right after load (window unfocused)");
                            }
                        }
                        Err(e) => log::warn!("voice-dictation preload failed: {e}"),
                    }
                }
            }
            WorkerMsg::Unload => {
                if WANT_LOADED.load(Ordering::Acquire) {
                    continue;
                }
                if recognizer.take().is_some() {
                    #[cfg(target_os = "linux")]
                    unsafe {
                        libc::malloc_trim(0);
                    }
                    log::info!("voice-dictation: unloaded Parakeet (window unfocused)");
                }
            }
            WorkerMsg::Transcribe {
                mut child,
                pcm_path,
                reply_tx,
            } => {
                // Stop ffmpeg cleanly off the GTK main thread so the UI never freezes.
                if let Some(mut c) = child.take() {
                    unsafe {
                        libc::kill(c.id() as i32, libc::SIGINT);
                    }
                    let _ = c.wait();
                }

                let result = (|| -> Result<String, String> {
                    let bytes = std::fs::read(&pcm_path)
                        .map_err(|e| format!("Failed to read recorded audio: {e}"))?;
                    let _ = std::fs::remove_file(&pcm_path);

                    // At least ~150ms of 16kHz s16le audio (4800 bytes)
                    if bytes.len() < 4800 {
                        return Ok(String::new());
                    }

                    let samples: Vec<f32> = bytes
                        .chunks_exact(2)
                        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
                        .collect();

                    if recognizer.is_none() {
                        recognizer = Some(load_recognizer()?);
                    }
                    let rec = recognizer.as_mut().expect("recognizer just initialized");
                    let started = std::time::Instant::now();
                    let text = rec.transcribe(SAMPLE_RATE, &samples).trim().to_string();
                    log::info!(
                        "voice-dictation: transcribed {:.1}s audio in {:.0}ms → {:?}",
                        samples.len() as f32 / SAMPLE_RATE as f32,
                        started.elapsed().as_millis(),
                        text
                    );
                    Ok(text)
                })();

                let _ = reply_tx.send_blocking(result);
            }
        }
    }
}

/// Start capturing 16 kHz mono s16le PCM audio into a temp file.
pub fn start_capture() -> Result<(Child, PathBuf), String> {
    // Ensure Parakeet is warming up while the user speaks if not already loaded.
    preload();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let pcm_path = PathBuf::from(format!("/tmp/wa_dictate_{ts}.pcm"));

    let audio_input = {
        let s = crate::ui::settings::AppSettings::load();
        if s.audio_input.is_empty() {
            "default".to_string()
        } else {
            s.audio_input
        }
    };

    let child = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-f",
            "pulse",
            "-i",
            &audio_input,
            "-ac",
            "1",
            "-ar",
            "16000",
            "-flush_packets",
            "1",
            "-f",
            "s16le",
        ])
        .arg(&pcm_path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to launch ffmpeg for dictation: {e}"))?;

    Ok((child, pcm_path))
}

/// Cancel an in-progress capture without transcribing (runs off the GTK thread).
pub fn cancel_capture(child: Option<Child>, pcm_path: PathBuf) {
    std::thread::spawn(move || {
        if let Some(mut c) = child {
            unsafe {
                libc::kill(c.id() as i32, libc::SIGINT);
            }
            let _ = c.wait();
        }
        let _ = std::fs::remove_file(&pcm_path);
    });
}

/// Stop capture, transcribe on the background Parakeet worker, and invoke
/// `on_done` on the GTK main thread with the transcribed text (or error).
pub fn stop_and_transcribe(
    child: Option<Child>,
    pcm_path: PathBuf,
    on_done: impl FnOnce(Result<String, String>) + 'static,
) {
    let (reply_tx, reply_rx) = async_channel::bounded(1);
    if worker_tx()
        .send(WorkerMsg::Transcribe {
            child,
            pcm_path,
            reply_tx,
        })
        .is_err()
    {
        on_done(Err("Voice dictation worker unavailable".to_string()));
        return;
    }

    gtk4::glib::MainContext::default().spawn_local(async move {
        let res = match reply_rx.recv().await {
            Ok(r) => r,
            Err(_) => Err("Voice dictation worker closed".to_string()),
        };
        on_done(res);
    });
}
