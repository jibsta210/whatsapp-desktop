//! Process-wide cache for `GdkTexture` objects loaded from disk.
//!
//! Lives on the GTK main thread (`thread_local`) — `GdkTexture` is reference
//! counted by the toolkit, so handing out clones is just a pointer bump.
//!
//! Performance properties:
//! - Cache hits require **zero filesystem syscalls** (`stat()` is skipped on hits
//!   because callers invoke [`invalidate`] whenever an avatar/file is overwritten,
//!   and entries are re-validated at most every 60 seconds).
//! - Missing paths are negatively cached for 30 seconds so repeated lookups for
//!   contacts without avatars don't hammer `stat()` on the GTK main thread.
//! - `MAX_ENTRIES = 1024` keeps small 96px avatars (~36 KB each) resident across
//!   sidebar + chat + picker without thrashing, bounded by `MAX_DECODED_BYTES`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use gtk4::gdk::Texture;
use gtk4::prelude::TextureExt;

const MAX_ENTRIES: usize = 1024;
const MAX_DECODED_BYTES: usize = 96 * 1024 * 1024;
const NEGATIVE_TTL: Duration = Duration::from_secs(30);
const REVALIDATE_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct CacheKey {
    path: PathBuf,
    max_dimension: Option<i32>,
}

struct Entry {
    texture: Texture,
    mtime: SystemTime,
    checked_at: Instant,
    last_used: u64,
    decoded_bytes: usize,
}

struct Cache {
    map: HashMap<CacheKey, Entry>,
    negative: HashMap<PathBuf, Instant>,
    decoded_bytes: usize,
    counter: u64,
    hits: u64,
    misses: u64,
}

impl Cache {
    fn new() -> Self {
        Self {
            map: HashMap::with_capacity(256),
            negative: HashMap::with_capacity(256),
            decoded_bytes: 0,
            counter: 0,
            hits: 0,
            misses: 0,
        }
    }

    fn evict_one(&mut self) {
        if let Some(victim) = self
            .map
            .iter()
            .min_by_key(|(_, e)| e.last_used)
            .map(|(k, _)| k.clone())
            && let Some(removed) = self.map.remove(&victim)
        {
            self.decoded_bytes = self.decoded_bytes.saturating_sub(removed.decoded_bytes);
        }
    }
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::new());
}

/// Load a full-resolution texture for a short-lived fullscreen viewer.
/// Full images are deliberately not cached: the viewer owns one at a time and
/// dropping it must release those decoded pixels immediately.
pub fn texture_from_filename<P: AsRef<Path>>(path: P) -> Option<Texture> {
    Texture::from_filename(path.as_ref()).ok()
}

/// Load a display-sized texture instead of retaining the source image at full
/// camera resolution. Use this for avatars, message bubbles, grids, and other
/// previews; reserve [`texture_from_filename`] for the fullscreen viewer.
pub fn texture_thumbnail<P: AsRef<Path>>(path: P, max_dimension: i32) -> Option<Texture> {
    load_texture(path.as_ref(), Some(max_dimension.max(1)))
}

fn load_texture(path: &Path, max_dimension: Option<i32>) -> Option<Texture> {
    let key = CacheKey {
        path: path.to_path_buf(),
        max_dimension,
    };

    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.counter += 1;
        let counter = c.counter;
        let now = Instant::now();

        // Fast path: positive cache hit with zero filesystem syscalls when
        // checked recently.
        if let Some(e) = c.map.get_mut(&key) {
            if now.duration_since(e.checked_at) < REVALIDATE_INTERVAL {
                e.last_used = counter;
                let tex = e.texture.clone();
                c.hits += 1;
                return Some(tex);
            }
            // Periodic mtime revalidation
            let cur_mtime = std::fs::metadata(path).ok().and_then(|m| m.modified().ok());
            if cur_mtime == Some(e.mtime) {
                e.checked_at = now;
                e.last_used = counter;
                let tex = e.texture.clone();
                c.hits += 1;
                return Some(tex);
            }
        }

        // Fast path: negative cache hit — file recently did not exist.
        if let Some(&neg_at) = c.negative.get(path) {
            if now.duration_since(neg_at) < NEGATIVE_TTL {
                c.hits += 1;
                return None;
            }
            c.negative.remove(path);
        }

        c.misses += 1;
        let mtime = match std::fs::metadata(path).ok().and_then(|m| m.modified().ok()) {
            Some(m) => m,
            None => {
                if c.negative.len() > 4096 {
                    c.negative.clear();
                }
                c.negative.insert(path.to_path_buf(), now);
                return None;
            }
        };

        let texture = match max_dimension {
            Some(max) => {
                let Some(pixbuf) =
                    gtk4::gdk_pixbuf::Pixbuf::from_file_at_scale(path, max, max, true).ok()
                else {
                    c.negative.insert(path.to_path_buf(), now);
                    return None;
                };
                Texture::for_pixbuf(&pixbuf)
            }
            None => match Texture::from_filename(path).ok() {
                Some(t) => t,
                None => {
                    c.negative.insert(path.to_path_buf(), now);
                    return None;
                }
            },
        };

        let decoded_bytes = (texture.width().max(0) as usize)
            .saturating_mul(texture.height().max(0) as usize)
            .saturating_mul(4);
        if let Some(stale) = c.map.remove(&key) {
            c.decoded_bytes = c.decoded_bytes.saturating_sub(stale.decoded_bytes);
        }
        if decoded_bytes <= MAX_DECODED_BYTES {
            c.decoded_bytes = c.decoded_bytes.saturating_add(decoded_bytes);
            c.map.insert(
                key,
                Entry {
                    texture: texture.clone(),
                    mtime,
                    checked_at: now,
                    last_used: counter,
                    decoded_bytes,
                },
            );
        }
        while c.map.len() > MAX_ENTRIES || c.decoded_bytes > MAX_DECODED_BYTES {
            c.evict_one();
        }
        Some(texture)
    })
}

/// Drop the entry (positive or negative) for `path`, if any. Use this when you
/// know the file at `path` was just written/overwritten and you want the next
/// render to pick up the new content immediately.
pub fn invalidate<P: AsRef<Path>>(path: P) {
    let target = path.as_ref();
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.negative.remove(target);
        let keys: Vec<_> = c
            .map
            .keys()
            .filter(|key| key.path == target)
            .cloned()
            .collect();
        for key in keys {
            if let Some(removed) = c.map.remove(&key) {
                c.decoded_bytes = c.decoded_bytes.saturating_sub(removed.decoded_bytes);
            }
        }
    });
}

/// Diagnostic: (entries, hits, misses). Useful for one-shot logging.
#[allow(dead_code)]
pub fn stats() -> (usize, u64, u64) {
    CACHE.with(|c| {
        let c = c.borrow();
        (c.map.len(), c.hits, c.misses)
    })
}
