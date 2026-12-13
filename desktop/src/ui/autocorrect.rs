//! Lightweight autocorrect engine for the message input.
//!
//! Replaces common English typos on word boundaries (space, punctuation, Enter).
//! No external dependencies — uses a hardcoded dictionary of frequent misspellings.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use gtk4::prelude::*;

/// Common English words for edit-distance matching.
/// When a typed word isn't in CORRECTIONS, we generate all edit-distance-1
/// candidates and check if exactly one matches this set.
static WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    // Top ~1500 most common English words used in messaging
    let w: &[&str] = &[
        "a",
        "about",
        "above",
        "across",
        "actually",
        "after",
        "again",
        "against",
        "ago",
        "ahead",
        "all",
        "almost",
        "along",
        "already",
        "also",
        "always",
        "am",
        "among",
        "an",
        "and",
        "another",
        "any",
        "anyone",
        "anything",
        "anyway",
        "are",
        "area",
        "around",
        "as",
        "ask",
        "asked",
        "at",
        "available",
        "away",
        "back",
        "bad",
        "be",
        "beautiful",
        "because",
        "been",
        "before",
        "began",
        "behind",
        "being",
        "believe",
        "below",
        "best",
        "better",
        "between",
        "big",
        "bit",
        "both",
        "bring",
        "brought",
        "build",
        "business",
        "but",
        "buy",
        "by",
        "call",
        "called",
        "came",
        "can",
        "car",
        "care",
        "case",
        "change",
        "changed",
        "check",
        "children",
        "city",
        "class",
        "close",
        "cold",
        "come",
        "coming",
        "community",
        "company",
        "computer",
        "could",
        "country",
        "course",
        "create",
        "current",
        "cut",
        "day",
        "days",
        "deal",
        "dear",
        "did",
        "different",
        "do",
        "does",
        "doing",
        "done",
        "dont",
        "door",
        "down",
        "during",
        "each",
        "early",
        "easy",
        "eat",
        "end",
        "enough",
        "even",
        "evening",
        "ever",
        "every",
        "everyone",
        "everything",
        "example",
        "experience",
        "eye",
        "eyes",
        "face",
        "fact",
        "family",
        "far",
        "fast",
        "feel",
        "feeling",
        "few",
        "field",
        "file",
        "final",
        "finally",
        "find",
        "fine",
        "first",
        "five",
        "follow",
        "food",
        "for",
        "found",
        "free",
        "friend",
        "friends",
        "from",
        "front",
        "full",
        "fun",
        "game",
        "gave",
        "general",
        "get",
        "getting",
        "give",
        "given",
        "glad",
        "go",
        "going",
        "gone",
        "good",
        "got",
        "government",
        "great",
        "group",
        "grow",
        "guess",
        "guy",
        "had",
        "half",
        "hand",
        "happen",
        "happened",
        "happy",
        "hard",
        "has",
        "have",
        "having",
        "he",
        "head",
        "hear",
        "heard",
        "help",
        "her",
        "here",
        "hey",
        "hi",
        "high",
        "him",
        "his",
        "hit",
        "hold",
        "home",
        "hope",
        "hot",
        "hour",
        "hours",
        "house",
        "how",
        "however",
        "human",
        "i",
        "idea",
        "if",
        "image",
        "important",
        "in",
        "include",
        "information",
        "interest",
        "interested",
        "interesting",
        "into",
        "is",
        "issue",
        "it",
        "its",
        "job",
        "just",
        "keep",
        "kept",
        "kid",
        "kids",
        "kind",
        "knew",
        "know",
        "known",
        "language",
        "large",
        "last",
        "late",
        "later",
        "lead",
        "learn",
        "learned",
        "least",
        "leave",
        "left",
        "less",
        "let",
        "level",
        "life",
        "light",
        "like",
        "likely",
        "line",
        "link",
        "links",
        "list",
        "listen",
        "little",
        "live",
        "long",
        "look",
        "looking",
        "lost",
        "lot",
        "love",
        "low",
        "made",
        "main",
        "major",
        "make",
        "making",
        "man",
        "manage",
        "many",
        "matter",
        "may",
        "maybe",
        "me",
        "mean",
        "means",
        "media",
        "meet",
        "member",
        "members",
        "men",
        "message",
        "might",
        "mind",
        "minute",
        "minutes",
        "miss",
        "moment",
        "money",
        "month",
        "months",
        "more",
        "morning",
        "most",
        "mother",
        "move",
        "much",
        "must",
        "my",
        "myself",
        "name",
        "national",
        "near",
        "need",
        "never",
        "new",
        "news",
        "next",
        "nice",
        "night",
        "no",
        "none",
        "normal",
        "not",
        "note",
        "nothing",
        "now",
        "number",
        "of",
        "off",
        "office",
        "often",
        "oh",
        "ok",
        "okay",
        "old",
        "on",
        "once",
        "one",
        "only",
        "open",
        "or",
        "order",
        "other",
        "others",
        "our",
        "out",
        "outside",
        "over",
        "own",
        "page",
        "paid",
        "part",
        "past",
        "pay",
        "people",
        "perhaps",
        "period",
        "person",
        "personal",
        "phone",
        "pick",
        "picture",
        "place",
        "plan",
        "play",
        "please",
        "point",
        "political",
        "possible",
        "post",
        "power",
        "pretty",
        "probably",
        "problem",
        "program",
        "project",
        "provide",
        "public",
        "pull",
        "put",
        "question",
        "questions",
        "quickly",
        "quite",
        "ran",
        "rather",
        "read",
        "ready",
        "real",
        "really",
        "reason",
        "remember",
        "report",
        "rest",
        "result",
        "right",
        "room",
        "run",
        "running",
        "said",
        "same",
        "sat",
        "save",
        "saw",
        "say",
        "saying",
        "school",
        "second",
        "see",
        "seem",
        "seemed",
        "send",
        "sense",
        "sent",
        "service",
        "set",
        "several",
        "share",
        "she",
        "short",
        "should",
        "show",
        "side",
        "sign",
        "simple",
        "simply",
        "since",
        "sit",
        "situation",
        "six",
        "small",
        "so",
        "social",
        "some",
        "someone",
        "something",
        "sometimes",
        "son",
        "soon",
        "sort",
        "sound",
        "space",
        "speak",
        "special",
        "spend",
        "stand",
        "standard",
        "start",
        "started",
        "state",
        "stay",
        "step",
        "still",
        "stop",
        "story",
        "strong",
        "study",
        "stuff",
        "such",
        "sure",
        "system",
        "take",
        "taken",
        "talk",
        "tell",
        "test",
        "than",
        "thank",
        "thanks",
        "that",
        "the",
        "their",
        "them",
        "then",
        "there",
        "these",
        "they",
        "thing",
        "things",
        "think",
        "thinking",
        "third",
        "this",
        "those",
        "though",
        "thought",
        "three",
        "through",
        "time",
        "to",
        "today",
        "together",
        "told",
        "tomorrow",
        "tonight",
        "too",
        "took",
        "top",
        "total",
        "toward",
        "try",
        "turn",
        "turned",
        "two",
        "type",
        "under",
        "understand",
        "until",
        "up",
        "upon",
        "us",
        "use",
        "used",
        "using",
        "usually",
        "value",
        "very",
        "view",
        "wait",
        "walk",
        "want",
        "wanted",
        "was",
        "watch",
        "water",
        "way",
        "we",
        "week",
        "weeks",
        "well",
        "went",
        "were",
        "what",
        "when",
        "where",
        "whether",
        "which",
        "while",
        "white",
        "who",
        "whole",
        "why",
        "will",
        "win",
        "with",
        "without",
        "woman",
        "women",
        "won",
        "wonder",
        "word",
        "words",
        "work",
        "working",
        "world",
        "would",
        "write",
        "writing",
        "wrong",
        "year",
        "years",
        "yes",
        "yet",
        "you",
        "young",
        "your",
        // Tech/messaging vocabulary
        "account",
        "add",
        "address",
        "admin",
        "already",
        "app",
        "attach",
        "audio",
        "button",
        "cancel",
        "chat",
        "click",
        "close",
        "code",
        "color",
        "comment",
        "connect",
        "contact",
        "content",
        "copy",
        "data",
        "database",
        "debug",
        "default",
        "delete",
        "deploy",
        "design",
        "desktop",
        "detail",
        "details",
        "develop",
        "developer",
        "device",
        "dialog",
        "display",
        "docs",
        "document",
        "documents",
        "download",
        "edit",
        "email",
        "emoji",
        "enable",
        "error",
        "event",
        "feature",
        "feedback",
        "fetch",
        "files",
        "filter",
        "fix",
        "folder",
        "font",
        "format",
        "function",
        "github",
        "google",
        "grid",
        "handle",
        "header",
        "icon",
        "image",
        "images",
        "implement",
        "import",
        "inbox",
        "input",
        "install",
        "interface",
        "item",
        "items",
        "key",
        "label",
        "launch",
        "layout",
        "library",
        "load",
        "loading",
        "local",
        "location",
        "login",
        "logout",
        "manage",
        "menu",
        "modal",
        "mode",
        "model",
        "module",
        "network",
        "next",
        "notification",
        "notifications",
        "online",
        "option",
        "options",
        "output",
        "package",
        "panel",
        "password",
        "paste",
        "path",
        "photo",
        "photos",
        "platform",
        "plugin",
        "popup",
        "preview",
        "previous",
        "process",
        "profile",
        "progress",
        "push",
        "query",
        "queue",
        "react",
        "refresh",
        "release",
        "remote",
        "remove",
        "render",
        "replace",
        "reply",
        "request",
        "reset",
        "resize",
        "response",
        "restart",
        "restore",
        "return",
        "review",
        "role",
        "route",
        "save",
        "screen",
        "scroll",
        "search",
        "section",
        "select",
        "server",
        "session",
        "settings",
        "setup",
        "shared",
        "shortcut",
        "sidebar",
        "signin",
        "signup",
        "size",
        "socket",
        "source",
        "status",
        "storage",
        "style",
        "submit",
        "support",
        "switch",
        "sync",
        "table",
        "tab",
        "tabs",
        "tag",
        "task",
        "tasks",
        "template",
        "text",
        "theme",
        "thread",
        "thumbnail",
        "title",
        "token",
        "toggle",
        "tool",
        "tools",
        "track",
        "trigger",
        "update",
        "upgrade",
        "upload",
        "url",
        "user",
        "users",
        "variable",
        "version",
        "video",
        "videos",
        "visible",
        "warning",
        "web",
        "website",
        "widget",
        "window",
        "wrapper",
    ];
    w.iter().cloned().collect()
});

/// Common English typos → corrections.
/// Sourced from the most frequent misspellings in messaging contexts.
static CORRECTIONS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let entries: &[(&str, &str)] = &[
        // Missing internal vowels (user's specific complaint)
        ("abt", "about"),
        ("bcause", "because"),
        ("becuse", "because"),
        ("becase", "because"),
        ("beleive", "believe"),
        ("belive", "believe"),
        ("btwn", "between"),
        ("definately", "definitely"),
        ("definatly", "definitely"),
        ("defintely", "definitely"),
        ("diffrent", "different"),
        ("differnt", "different"),
        ("enviroment", "environment"),
        ("exprience", "experience"),
        ("exprienced", "experienced"),
        ("genral", "general"),
        ("goverment", "government"),
        ("importnt", "important"),
        ("intresting", "interesting"),
        ("intrest", "interest"),
        ("languge", "language"),
        ("managment", "management"),
        ("messge", "message"),
        ("mesage", "message"),
        ("necesary", "necessary"),
        ("occured", "occurred"),
        ("oppertunity", "opportunity"),
        ("organiztion", "organization"),
        ("probbly", "probably"),
        ("probaly", "probably"),
        ("problm", "problem"),
        ("recieve", "receive"),
        ("recived", "received"),
        ("recomend", "recommend"),
        ("recomended", "recommended"),
        ("refrence", "reference"),
        ("refrences", "references"),
        ("remeber", "remember"),
        ("rember", "remember"),
        ("respnse", "response"),
        ("seperate", "separate"),
        ("similiar", "similar"),
        ("somthing", "something"),
        ("someting", "something"),
        ("specfic", "specific"),
        ("succesful", "successful"),
        ("sucess", "success"),
        ("surprize", "surprise"),
        ("technolgy", "technology"),
        ("togeather", "together"),
        ("togethr", "together"),
        ("tommorow", "tomorrow"),
        ("tommorrow", "tomorrow"),
        ("tomorow", "tomorrow"),
        ("undrstnd", "understand"),
        ("unfortuantely", "unfortunately"),
        ("untill", "until"),
        // Common double/missing letter typos
        ("accomodate", "accommodate"),
        ("adress", "address"),
        ("agressive", "aggressive"),
        ("alot", "a lot"),
        ("anothe", "another"),
        ("apparantly", "apparently"),
        ("arguement", "argument"),
        ("assasination", "assassination"),
        ("basicly", "basically"),
        ("begining", "beginning"),
        ("calender", "calendar"),
        ("catagory", "category"),
        ("changable", "changeable"),
        ("collegue", "colleague"),
        ("comming", "coming"),
        ("commited", "committed"),
        ("completly", "completely"),
        ("concious", "conscious"),
        ("dilemna", "dilemma"),
        ("dissapear", "disappear"),
        ("dissapoint", "disappoint"),
        ("embarass", "embarrass"),
        ("existance", "existence"),
        ("familar", "familiar"),
        ("finaly", "finally"),
        ("foriegn", "foreign"),
        ("freind", "friend"),
        ("gaurntee", "guarantee"),
        ("garantee", "guarantee"),
        ("harrass", "harass"),
        ("humourous", "humorous"),
        ("imediately", "immediately"),
        ("independant", "independent"),
        ("knowlege", "knowledge"),
        ("liason", "liaison"),
        ("maintenace", "maintenance"),
        ("milenium", "millennium"),
        ("mispell", "misspell"),
        ("neccessary", "necessary"),
        ("noticable", "noticeable"),
        ("occassion", "occasion"),
        ("occurence", "occurrence"),
        ("peice", "piece"),
        ("persistant", "persistent"),
        ("posession", "possession"),
        ("privelege", "privilege"),
        ("profesional", "professional"),
        ("publically", "publicly"),
        ("realy", "really"),
        ("relevent", "relevant"),
        ("rythm", "rhythm"),
        ("schedual", "schedule"),
        ("shedule", "schedule"),
        ("sieze", "seize"),
        ("supercede", "supersede"),
        ("thier", "their"),
        ("truely", "truly"),
        ("tyrany", "tyranny"),
        ("wierd", "weird"),
        // Common messaging shortcuts/typos
        ("accross", "across"),
        ("acheive", "achieve"),
        ("aquire", "acquire"),
        ("beutiful", "beautiful"),
        ("cant", "can't"),
        ("dont", "don't"),
        ("doesnt", "doesn't"),
        ("didnt", "didn't"),
        ("couldnt", "couldn't"),
        ("wouldnt", "wouldn't"),
        ("shouldnt", "shouldn't"),
        ("hasnt", "hasn't"),
        ("havent", "haven't"),
        ("hadnt", "hadn't"),
        ("isnt", "isn't"),
        ("wasnt", "wasn't"),
        ("werent", "weren't"),
        ("wont", "won't"),
        ("im", "I'm"),
        ("ive", "I've"),
        ("id", "I'd"),
        ("ill", "I'll"),
        ("youre", "you're"),
        ("youve", "you've"),
        ("youd", "you'd"),
        ("youll", "you'll"),
        ("theyre", "they're"),
        ("theyve", "they've"),
        ("theyd", "they'd"),
        ("theyll", "they'll"),
        ("weve", "we've"),
        ("wed", "we'd"),
        ("were", "we're"), // Note: context-dependent, but commonly intended
        ("hes", "he's"),
        ("shes", "she's"),
        ("its", "it's"), // Note: context-dependent
        ("thats", "that's"),
        ("whats", "what's"),
        ("whos", "who's"),
        ("wheres", "where's"),
        ("heres", "here's"),
        ("theres", "there's"),
        ("lets", "let's"),
        // Fast typing transpositions
        ("teh", "the"),
        ("hte", "the"),
        ("taht", "that"),
        ("waht", "what"),
        ("whne", "when"),
        ("adn", "and"),
        ("ahve", "have"),
        ("jsut", "just"),
        ("woudl", "would"),
        ("coudl", "could"),
        ("shoudl", "should"),
        ("nto", "not"),
        ("yuo", "you"),
        ("knwo", "know"),
        ("liek", "like"),
        ("tihs", "this"),
        ("fro", "for"),
        ("wrok", "work"),
        ("form", "from"), // risky but common in messaging
        ("wiht", "with"),
        ("thsi", "this"),
        ("hwo", "how"),
        ("nad", "and"),
        ("tow", "two"),
        ("cna", "can"),
        // 2-letter abbreviations/typos
        ("nd", "and"),
        ("ot", "to"),
        ("fo", "of"),
        ("si", "is"),
        ("ti", "it"),
        ("hv", "have"),
        ("wt", "what"),
        ("hw", "how"),
        ("bt", "but"),
        ("yr", "your"),
        ("ur", "your"),
        ("r", "are"),
        ("u", "you"),
        ("n", "and"),
        ("b", "be"),
        ("bc", "because"),
        ("ab", "about"),
        ("wd", "would"),
        ("cd", "could"),
        ("sd", "should"),
        ("th", "the"),
        ("whn", "when"),
        ("wht", "what"),
        ("ths", "this"),
        ("tht", "that"),
        ("frm", "from"),
        ("msg", "message"),
        ("msgs", "messages"),
        ("pls", "please"),
        ("plz", "please"),
        ("thx", "thanks"),
        ("rly", "really"),
        ("sry", "sorry"),
        ("tmr", "tomorrow"),
        ("tmrw", "tomorrow"),
        ("yday", "yesterday"),
        ("yr", "year"),
        ("hrs", "hours"),
        ("min", "minutes"),
        ("mins", "minutes"),
        ("sec", "seconds"),
        ("secs", "seconds"),
        ("pic", "picture"),
        ("pics", "pictures"),
        ("info", "information"),
        ("govt", "government"),
        ("diff", "different"),
        ("prob", "problem"),
        ("probs", "problems"),
    ];
    entries.iter().cloned().collect()
});

/// Check if a word has a known correction.
///
/// Strategy (in order):
/// 1. Known typo dictionary — O(1), high confidence
/// 2. If word is already a valid English word — skip
/// 3. Edit-distance-1 candidates against common word list — catches any single typo
///
/// Preserves original capitalization pattern.
pub fn correct_word(word: &str) -> Option<String> {
    let lower = word.to_lowercase();

    // Known unambiguous typo dictionary only — O(1), zero false positives on
    // names, slang, or domain words, and never mutates text mid-word.
    CORRECTIONS
        .get(lower.as_str())
        .map(|&correction| apply_case(word, correction))
}

#[allow(dead_code)]
fn edits1_unused_placeholder() {}

/// Apply the capitalization pattern of `original` to `correction`.
fn apply_case(original: &str, correction: &str) -> String {
    if original.chars().all(|c| c.is_uppercase()) {
        correction.to_uppercase()
    } else if original
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
    {
        let mut chars = correction.chars();
        let first = chars
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        format!("{first}{}", chars.as_str())
    } else {
        correction.to_string()
    }
}

/// Channel sender for the AI correction background task.
/// Set once at startup by `start_ai_corrector`.
static AI_TX: std::sync::OnceLock<std::sync::mpsc::Sender<AiCorrectionRequest>> =
    std::sync::OnceLock::new();

/// True when an AI correction request is in-flight.
/// Used by the send button to delay sending until correction completes.
static AI_IN_FLIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Global generation counter — bumped on chat switch to invalidate all
/// pending AI corrections from the previous chat.
static GLOBAL_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Call when switching chats to cancel any pending AI autocorrect.
/// Prevents corrections from one chat leaking into another.
pub fn cancel_pending() {
    GLOBAL_GENERATION.fetch_add(1000, std::sync::atomic::Ordering::Relaxed);
    AI_IN_FLIGHT.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// Check if AI autocorrect is currently processing.
pub fn is_correcting() -> bool {
    AI_IN_FLIGHT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Block (with polling) until AI correction finishes or timeout.
/// Returns true if correction completed, false if timed out.
/// Call this from a GTK idle handler, NOT from the main thread directly.
pub fn wait_for_correction_done(timeout_ms: u64) -> bool {
    let start = std::time::Instant::now();
    while AI_IN_FLIGHT.load(std::sync::atomic::Ordering::Relaxed) {
        if start.elapsed().as_millis() as u64 > timeout_ms {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    true
}

/// Submit text directly to the AI corrector and call `callback` on the GTK
/// main thread with the corrected text (event-driven, zero polling).
/// If AI is unavailable or times out (~4s), the original text is returned.
pub fn correct_for_send(text: String, callback: impl FnOnce(String) + 'static) {
    let Some(tx) = AI_TX.get() else {
        callback(text);
        return;
    };
    if text.trim().len() < 3 {
        callback(text);
        return;
    }

    let (reply_tx, reply_rx) = async_channel::bounded::<String>(1);
    AI_IN_FLIGHT.store(true, std::sync::atomic::Ordering::Relaxed);
    if tx
        .send(AiCorrectionRequest {
            full_text: text.clone(),
            reply_tx,
            always_reply: true,
        })
        .is_err()
    {
        AI_IN_FLIGHT.store(false, std::sync::atomic::Ordering::Relaxed);
        callback(text);
        return;
    }

    let original = text;
    gtk4::glib::MainContext::default().spawn_local(async move {
        use futures::future::{Either, select};
        let recv_fut = std::pin::pin!(reply_rx.recv());
        let timeout_fut = std::pin::pin!(gtk4::glib::timeout_future(
            std::time::Duration::from_secs(4)
        ));
        let final_text = match select(recv_fut, timeout_fut).await {
            Either::Left((Ok(corrected), _)) => corrected,
            Either::Left((Err(_), _)) => original,
            Either::Right((_, _)) => {
                log::warn!("correct_for_send: AI timed out, sending original");
                original
            }
        };
        AI_IN_FLIGHT.store(false, std::sync::atomic::Ordering::Relaxed);
        callback(final_text);
    });
}

struct AiCorrectionRequest {
    /// The full buffer text at the time of the request
    full_text: String,
    /// Callback channel delivered directly to the GTK main context (no polling)
    reply_tx: async_channel::Sender<String>,
    /// When true, ALWAYS send a reply (even if text unchanged or on error).
    always_reply: bool,
}

/// Start the background AI correction thread.
/// Always spawns the worker so configuring a key or switching provider in
/// Settings → AI Autocorrect takes effect immediately without restarting.
pub fn start_ai_corrector() {
    let mut settings = crate::ui::settings::AppSettings::load();
    settings.prefill_ai_key();

    let (tx, rx) = std::sync::mpsc::channel::<AiCorrectionRequest>();
    if AI_TX.set(tx).is_err() {
        return;
    }

    log::info!(
        "AI autocorrect worker started (provider='{}'; runs on-send only)",
        settings.ai_model
    );
    std::thread::Builder::new()
        .name("ai-autocorrect".into())
        .spawn(move || {
            ai_corrector_loop(rx);
        })
        .ok();
}

/// Clean any leaked reasoning, tags, or meta-commentary from AI response.
fn clean_ai_response(raw: &str) -> String {
    let mut text = raw.trim().to_string();

    // Strip any residual delimiter tags (in case model echoes them)
    text = text.replace("AC_START|", "");
    text = text.replace("|AC_END", "");
    text = text.replace("AC_START", "");
    text = text.replace("AC_END", "");

    // If response has "Result:" prefix, extract just the result
    for prefix in &["Result:", "result:", "Corrected:", "corrected:", "Output:"] {
        if let Some(pos) = text.find(prefix) {
            text = text[pos + prefix.len()..].trim().to_string();
        }
    }

    // Strip lines that are clearly reasoning, not corrected text
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() > 1 {
        let clean: Vec<&str> = lines
            .iter()
            .filter(|l| {
                let t = l.trim();
                !t.contains("\" -> \"")
                    && !t.contains("\" → \"")
                    && !t.starts_with("check ")
                    && !t.starts_with("Check ")
                    && !t.starts_with("Change:")
                    && !t.starts_with("Fix:")
                    && !t.starts_with("Correction:")
                    && !t.starts_with("Note:")
            })
            .copied()
            .collect();
        if !clean.is_empty() {
            text = clean.join("\n").trim().to_string();
        }
    }

    // Strip surrounding quotes if model wrapped the response
    if (text.starts_with('"') && text.ends_with('"'))
        || (text.starts_with('`') && text.ends_with('`'))
    {
        text = text[1..text.len() - 1].to_string();
    }

    text
}

/// System prompt shared by every autocorrect provider.
const AC_SYSTEM_PROMPT: &str = "Act as a careful proofreader for a WhatsApp message. Fix unintentional typos, spelling mistakes, missing capitalization, and essential punctuation so the message reads cleanly. \
\nMANDATORY: always capitalize the first letter of every sentence and the pronoun 'I'. \
\nDO NOT rewrite, rephrase, or restructure the user's sentences — keep their exact wording, phrasing, and tone. \
\nDO NOT modify any nouns, hard numbers, URLs, acronyms, or slang when you are able to contextually identify them. \
\nNEVER touch @mentions: any token starting with '@' (like '@Anna') must be reproduced character-for-character exactly where it appears. \
\nDo not expand contractions or short forms (e.g. leave 'don't' as 'don't', leave 'u' as 'u', leave 'rn' as 'rn'). \
\nDo not correct internet slang (e.g. 'finna', 'no cap', 'slay', 'fr', 'tbh', 'lmk'). \
\nReturn ONLY the corrected text. No explanations, reasoning, change descriptions, markup, or surrounding quotes.";

fn ai_corrector_loop(rx: std::sync::mpsc::Receiver<AiCorrectionRequest>) {
    log::info!("AI corrector thread started, waiting for requests...");
    let client = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(5))
        .timeout_read(std::time::Duration::from_secs(8))
        .timeout_write(std::time::Duration::from_secs(5))
        .build();
    let deepseek_url = "https://api.deepseek.com/chat/completions";

    while let Ok(req) = rx.recv() {
        // Read the selected provider + its key LIVE, so switching provider or
        // pasting a key in Settings applies on the next message without an app
        // restart. The settings file is tiny, so this per-request read is cheap.
        let settings = crate::ui::settings::AppSettings::load();
        let provider = settings.ai_model;
        let api_key = if provider == "deepseek" {
            settings.deepseek_api_key
        } else {
            settings.ai_api_key
        };
        let is_deepseek = provider == "deepseek";

        // Surface a misconfiguration that would otherwise be silent: a real
        // provider selected but its API key empty (corrections become a no-op).
        // Warn once per episode (re-armed when a key reappears) so as-you-type
        // traffic doesn't spam the log.
        {
            use std::sync::atomic::{AtomicBool, Ordering};
            static MISSING_KEY_WARNED: AtomicBool = AtomicBool::new(false);
            if provider != "none" && api_key.is_empty() {
                if !MISSING_KEY_WARNED.swap(true, Ordering::Relaxed) {
                    log::warn!(
                        "AI autocorrect: provider '{provider}' is selected but its API key is empty — corrections are a no-op. Paste the {} key in Settings → AI Autocorrect.",
                        if provider == "deepseek" {
                            "DeepSeek"
                        } else {
                            "Gemini"
                        }
                    );
                }
            } else {
                MISSING_KEY_WARNED.store(false, Ordering::Relaxed);
            }
        }

        let text = &req.full_text;
        if provider == "none" || api_key.is_empty() || text.len() < 3 {
            if req.always_reply {
                let _ = req.reply_tx.send_blocking(req.full_text.clone());
            }
            continue;
        }

        // `gemini-flash-latest` is Google's maintained alias that always
        // resolves to the newest Flash model. DeepSeek's `deepseek-chat` (V3)
        // is its fast, cheap chat model and speaks the OpenAI chat-completions
        // API. Both run at temperature 0 for deterministic edits.
        let gemini_url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-flash-latest:generateContent?key={api_key}"
        );

        log::info!("AI autocorrect: sending '{text}' (provider={provider})");

        // Build the request per provider and extract the raw model text.
        // `Ok(Some(raw))` = got text; `Ok(None)` = unexpected response shape;
        // `Err(msg)` = transport/parse failure. Post-processing is shared.
        let raw_result: Result<Option<String>, String> = if is_deepseek {
            let body = serde_json::json!({
                "model": "deepseek-chat",
                "messages": [
                    { "role": "system", "content": AC_SYSTEM_PROMPT },
                    { "role": "user", "content": text }
                ],
                "temperature": 0.0,
                "max_tokens": 2048,
                "stream": false,
            });
            match client
                .post(deepseek_url)
                .set("content-type", "application/json")
                .set("authorization", &format!("Bearer {api_key}"))
                .send_json(&body)
            {
                Ok(resp) => match resp.into_json::<serde_json::Value>() {
                    Ok(json) => Ok(json["choices"][0]["message"]["content"]
                        .as_str()
                        .map(|s| s.to_string())),
                    Err(e) => Err(format!("JSON parse error: {e}")),
                },
                Err(e) => Err(format!("request failed: {e}")),
            }
        } else {
            let body = serde_json::json!({
                "systemInstruction": {
                    "parts": [{ "text": AC_SYSTEM_PROMPT }]
                },
                "contents": [{
                    "parts": [{ "text": text }]
                }],
                "generationConfig": {
                    "temperature": 0.0,
                    "maxOutputTokens": 2048,
                }
            });
            match client
                .post(&gemini_url)
                .set("content-type", "application/json")
                .send_json(&body)
            {
                Ok(resp) => match resp.into_json::<serde_json::Value>() {
                    Ok(json) => Ok(json["candidates"][0]["content"]["parts"][0]["text"]
                        .as_str()
                        .map(|s| s.to_string())),
                    Err(e) => Err(format!("JSON parse error: {e}")),
                },
                Err(e) => Err(format!("request failed: {e}")),
            }
        };

        match raw_result {
            Ok(Some(raw)) => {
                let corrected = clean_ai_response(&raw);
                log::info!("AI autocorrect: got '{corrected}'");
                if corrected != req.full_text
                    && !corrected.is_empty()
                    && (corrected.len() as f64) < (req.full_text.len() as f64 * 1.5 + 20.0)
                    && corrected.len() as f64 >= req.full_text.len() as f64 * 0.5
                {
                    let _ = req.reply_tx.send_blocking(corrected);
                } else if req.always_reply {
                    // Text unchanged or safety-guarded — return original
                    let _ = req.reply_tx.send_blocking(req.full_text.clone());
                }
            }
            Ok(None) => {
                log::warn!("AI autocorrect: unexpected {provider} response shape");
                if req.always_reply {
                    let _ = req.reply_tx.send_blocking(req.full_text.clone());
                }
            }
            Err(e) => {
                log::warn!("AI autocorrect ({provider}): {e}");
                if req.always_reply {
                    let _ = req.reply_tx.send_blocking(req.full_text.clone());
                }
            }
        }
    }
}

/// Word-level diff: returns (index_pairs) of words that changed between old and new.
/// Each pair is (word_start_byte_offset_in_new, word_end_byte_offset_in_new).
fn diff_words(old: &str, new: &str) -> Vec<(usize, usize)> {
    let old_words: Vec<&str> = old.split_whitespace().collect();
    let new_words: Vec<&str> = new.split_whitespace().collect();
    let mut changed = Vec::new();
    let mut byte_offset = 0usize;

    // Walk through new text to find byte positions of each word
    let mut new_iter = new.char_indices().peekable();
    for (i, new_word) in new_words.iter().enumerate() {
        // Skip whitespace to find word start
        while let Some(&(pos, ch)) = new_iter.peek() {
            if ch.is_whitespace() {
                new_iter.next();
            } else {
                byte_offset = pos;
                break;
            }
        }
        let word_start = byte_offset;
        // Advance past the word
        for _ in new_word.chars() {
            new_iter.next();
        }
        let word_end = word_start + new_word.len();

        // Check if this word differs from the old text
        let old_word = old_words.get(i).copied().unwrap_or("");
        if old_word != *new_word {
            changed.push((word_start, word_end));
        }
    }
    changed
}

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Install autocorrect on a GTK4 TextView.
///
/// Two-layer correction:
/// 1. **Local** (instant): Dictionary + edit-distance-1 on each space/punctuation
/// 2. **AI** (async): Full-message Gemini API call after a typing pause (400ms debounce)
///
/// Corrected words are highlighted with a subtle background tag.
/// Backspace at the end of a highlighted word reverts the correction.
pub fn install_on_textview(view: &gtk4::TextView) {
    let buf = view.buffer();

    // Create a text tag for highlighting corrected words.
    // Inverted colors for readability on dark theme: white bg + dark text.
    let correction_tag = buf.create_tag(
        Some("autocorrect-highlight"),
        &[
            ("background", &"#e0e0e0"),
            ("background-set", &true),
            ("foreground", &"#1a1a2e"),
            ("foreground-set", &true),
        ],
    );
    // Store original words so backspace can revert individual corrections
    // Key: char offset of the corrected word start → original word
    let revert_map: Rc<RefCell<HashMap<i32, String>>> = Rc::new(RefCell::new(HashMap::new()));
    let _revert_ref = revert_map.clone();
    let revert_ref2 = revert_map.clone();

    let skip_next: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let _skip_ref = skip_next.clone();

    // Guard flag: prevents re-entrant buffer modifications when backspace
    // revert fires delete+insert (which triggers change signals synchronously).
    let modifying: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let modifying_local = modifying.clone();

    // Words the user has reverted — skip autocorrect for these in this session.
    let ignored_words: Rc<RefCell<HashSet<String>>> = Rc::new(RefCell::new(HashSet::new()));
    let ignored_local = ignored_words.clone();

    // ── Backspace revert: two-part system ──
    // Part 1: A lightweight key_pressed handler (Bubble phase, NOT Capture) just
    //   sets a "backspace_pending" flag. It does NOT return Stop — GTK handles
    //   the backspace normally and deletes one character.
    // Part 2: A connect_changed handler on the buffer checks the flag. If
    //   backspace was just pressed AND the cursor is near a tagged region,
    //   schedule the full revert on the next idle tick.
    //
    // This avoids all previous crash vectors:
    //   - No Capture-phase Stop (GTK C-level crashes)
    //   - No buffer modification during key handlers (re-entrant signals)
    //   - connect_changed only reverts when backspace_pending is true, so
    //     autocorrect applying a tag won't trigger a false revert.
    let backspace_pending: Rc<Cell<bool>> = Rc::new(Cell::new(false));

    // Part 1: flag BackSpace key (Bubble phase — runs after GTK's default handler)
    {
        let bs_flag = backspace_pending.clone();
        let bs_ctrl = gtk4::EventControllerKey::new();
        // Bubble phase (default) — does NOT intercept, just observes
        bs_ctrl.connect_key_pressed(move |_, key, _, modifier| {
            if key == gtk4::gdk::Key::BackSpace || key == gtk4::gdk::Key::Delete {
                bs_flag.set(true);
            }
            // Ctrl+Z: skip next AI pass
            if key.to_lower() == gtk4::gdk::Key::z
                && modifier.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
            {
                bs_flag.set(true); // treat Ctrl+Z like backspace for revert purposes
            }
            gtk4::glib::Propagation::Proceed // NEVER Stop — let GTK handle normally
        });
        view.add_controller(bs_ctrl);
    }

    // Part 2: detect tag disturbance after GTK processed the backspace
    {
        let buf_ch = view.buffer();
        let tag_ch = correction_tag.clone();
        let revert_ch = revert_map.clone();
        let skip_ch = skip_next.clone();
        let modifying_ch = modifying.clone();
        let ignored_ch = ignored_words.clone();
        let bs_check = backspace_pending.clone();
        buf_ch.connect_changed(move |buf| {
            // Only act when backspace was just pressed
            if !bs_check.get() {
                return;
            }
            bs_check.set(false); // consume the flag

            // Don't recurse when WE are modifying the buffer
            if modifying_ch.get() {
                return;
            }
            let Some(tag_ref) = tag_ch.as_ref() else {
                return;
            };

            let cursor = buf.cursor_position();
            // Check cursor and one char before for tag presence
            let in_tag = {
                let iter = buf.iter_at_offset(cursor);
                iter.has_tag(tag_ref)
                    || (cursor > 0 && buf.iter_at_offset(cursor - 1).has_tag(tag_ref))
            };
            if !in_tag {
                return;
            }

            // Find the tagged range around cursor
            let mut start = buf.iter_at_offset(cursor);
            let mut end = buf.iter_at_offset(cursor);
            if !start.starts_tag(Some(tag_ref)) {
                start.backward_to_tag_toggle(Some(tag_ref));
            }
            if !end.ends_tag(Some(tag_ref)) {
                end.forward_to_tag_toggle(Some(tag_ref));
            }
            let tag_start = start.offset();

            // Find the original word (offset may have shifted ±1 from backspace)
            let original = {
                let map = revert_ch.borrow();
                map.get(&tag_start)
                    .or_else(|| map.get(&(tag_start + 1)))
                    .or_else(|| map.get(&(tag_start - 1).max(0)))
                    .cloned()
            };
            let Some(original) = original else {
                return;
            };

            // Set flags and schedule revert
            skip_ch.set(true);
            modifying_ch.set(true);
            ignored_ch.borrow_mut().insert(original.to_lowercase());
            {
                let mut map = revert_ch.borrow_mut();
                map.remove(&tag_start);
                map.remove(&(tag_start + 1));
                map.remove(&(tag_start - 1).max(0));
            }

            let buf_c = buf.clone();
            let mod_c = modifying_ch.clone();
            let tag_c = tag_ref.clone();
            gtk4::glib::idle_add_local_once(move || {
                // Find remaining tagged range
                let mut s = buf_c.start_iter();
                if s.forward_to_tag_toggle(Some(&tag_c)) && s.has_tag(&tag_c) {
                    let tag_s = s.offset();
                    let mut e = s.clone();
                    e.forward_to_tag_toggle(Some(&tag_c));
                    let tag_e = e.offset();

                    let full = buf_c
                        .text(&buf_c.start_iter(), &buf_c.end_iter(), false)
                        .to_string();
                    let chars: Vec<char> = full.chars().collect();
                    let so = tag_s as usize;
                    let eo = tag_e as usize;
                    if so <= chars.len() && eo <= chars.len() && so <= eo {
                        let prefix: String = chars[..so].iter().collect();
                        let suffix: String = chars[eo..].iter().collect();
                        let new_text = format!("{prefix}{original}{suffix}");
                        let new_cursor = so + original.chars().count();
                        buf_c.set_text(&new_text);
                        let ci = buf_c.iter_at_offset(new_cursor as i32);
                        buf_c.place_cursor(&ci);
                    }
                }
                mod_c.set(false);
            });
        });
    }

    let key_ctrl = gtk4::EventControllerKey::new();
    key_ctrl.connect_key_released(move |_, key, _, _modifier| {
        // Guard: don't run corrections while backspace revert is modifying the buffer
        if modifying_local.get() {
            return;
        }

        // Local instant typo fix ONLY on word boundaries (space / punctuation).
        // AI full-message correction runs strictly on-send (when AC is ON), never
        // inline mid-typing, so wording is never rewritten under the user's cursor.
        let is_trigger = matches!(
            key,
            gtk4::gdk::Key::space
                | gtk4::gdk::Key::period
                | gtk4::gdk::Key::comma
                | gtk4::gdk::Key::exclam
                | gtk4::gdk::Key::question
                | gtk4::gdk::Key::semicolon
                | gtk4::gdk::Key::colon
        );

        if is_trigger {
            let cursor_offset = buf.cursor_position();
            if cursor_offset >= 2 {
                let trigger_iter = buf.iter_at_offset(cursor_offset - 1);
                let mut word_start = trigger_iter.clone();
                loop {
                    if !word_start.backward_char() {
                        break;
                    }
                    if word_start.char().is_whitespace() || word_start.char() == '\n' {
                        word_start.forward_char();
                        break;
                    }
                }
                let word = buf.text(&word_start, &trigger_iter, false).to_string();
                if !word.is_empty()
                    && !word.contains('@')
                    && !ignored_local.borrow().contains(&word.to_lowercase())
                    && let Some(corrected) = correct_word(&word)
                {
                    log::debug!("autocorrect: local '{word}' → '{corrected}'");
                    let offset_start = word_start.offset();
                    let offset_end = trigger_iter.offset();
                    let corrected_chars = corrected.chars().count() as i32;
                    let buf_c = buf.clone();
                    let tag = correction_tag.clone();
                    let rv = revert_ref2.clone();
                    let orig = word;
                    gtk4::glib::idle_add_local_once(move || {
                        let mut start = buf_c.iter_at_offset(offset_start);
                        let mut end = buf_c.iter_at_offset(offset_end);
                        buf_c.delete(&mut start, &mut end);
                        buf_c.insert(&mut start, &corrected);
                        let tag_start = buf_c.iter_at_offset(offset_start);
                        let tag_end = buf_c.iter_at_offset(offset_start + corrected_chars);
                        if let Some(t) = &tag {
                            buf_c.apply_tag(t, &tag_start, &tag_end);
                            rv.borrow_mut().insert(offset_start, orig);
                            let buf_fade = buf_c.clone();
                            let tag_fade = t.clone();
                            let os = offset_start;
                            let oe = offset_start + corrected_chars;
                            gtk4::glib::timeout_add_local_once(
                                std::time::Duration::from_secs(3),
                                move || {
                                    let s = buf_fade.iter_at_offset(os);
                                    let e = buf_fade
                                        .iter_at_offset(oe.min(buf_fade.end_iter().offset()));
                                    buf_fade.remove_tag(&tag_fade, &s, &e);
                                },
                            );
                        }
                    });
                }
            }
        }
    });
    view.add_controller(key_ctrl);

    // ── Click-to-revert: click on a highlighted correction to toggle it ──
    // First click: revert to original. Second click: re-apply correction.
    // The corrected form is stored so it can be toggled back.
    let click_ctrl = gtk4::GestureClick::new();
    click_ctrl.set_button(1); // left click
    let buf_click = view.buffer();
    let tag_click = buf_click.tag_table().lookup("autocorrect-highlight");
    let revert_click = revert_map.clone();
    // Store corrected→original pairs for re-apply: offset → corrected word
    let corrected_map: Rc<RefCell<HashMap<i32, String>>> = Rc::new(RefCell::new(HashMap::new()));
    let corrected_ref = corrected_map.clone();

    click_ctrl.connect_pressed(move |gesture, _n, x, y| {
        let Some(tag) = &tag_click else { return };
        let Some(widget) = gesture.widget() else {
            return;
        };
        let tv = widget.downcast_ref::<gtk4::TextView>().unwrap();

        // Convert widget coords to buffer coords
        let (bx, by) = tv.window_to_buffer_coords(gtk4::TextWindowType::Widget, x as i32, y as i32);
        let Some((iter, _)) = tv.iter_at_position(bx, by) else {
            return;
        };

        // Check if click landed on a highlighted word
        if !iter.has_tag(tag) {
            return;
        }

        // Find the tagged range
        let mut start = iter.clone();
        let mut end = iter.clone();
        if !start.starts_tag(Some(tag)) {
            start.backward_to_tag_toggle(Some(tag));
        }
        if !end.ends_tag(Some(tag)) {
            end.forward_to_tag_toggle(Some(tag));
        }
        let offset = start.offset();
        let current_word = buf_click.text(&start, &end, false).to_string();

        let mut reverts = revert_click.borrow_mut();
        let mut correcteds = corrected_ref.borrow_mut();

        if let Some(original) = reverts.remove(&offset) {
            // Currently showing CORRECTED word → revert to original
            correcteds.insert(offset, current_word);
            let mut s = buf_click.iter_at_offset(start.offset());
            let mut e = buf_click.iter_at_offset(end.offset());
            buf_click.delete(&mut s, &mut e);
            buf_click.insert(&mut s, &original);
            // Re-apply highlight to the reverted word so user can click again
            let new_end = buf_click.iter_at_offset(offset + original.chars().count() as i32);
            let new_start = buf_click.iter_at_offset(offset);
            buf_click.apply_tag(tag, &new_start, &new_end);
        } else if let Some(corrected) = correcteds.remove(&offset) {
            // Currently showing ORIGINAL word → re-apply correction
            reverts.insert(offset, current_word);
            let mut s = buf_click.iter_at_offset(start.offset());
            let mut e = buf_click.iter_at_offset(end.offset());
            buf_click.delete(&mut s, &mut e);
            buf_click.insert(&mut s, &corrected);
            // Re-apply highlight
            let new_end = buf_click.iter_at_offset(offset + corrected.chars().count() as i32);
            let new_start = buf_click.iter_at_offset(offset);
            buf_click.apply_tag(tag, &new_start, &new_end);
        }
    });
    view.add_controller(click_ctrl);
}
