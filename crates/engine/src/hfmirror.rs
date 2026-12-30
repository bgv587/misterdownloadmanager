//! Hugging Face mirrors: the same files served from servers nearer China
//! (`hf-mirror.net`, `hf-mirror.com`, `aifasthub.com`), for a download whose address is a file
//! of `huggingface.co` or `hf.co`.
//!
//! A mirror isn't another kind of download: it becomes one of the download's mirrors
//! (`crate::mirrors`), so its parts count only once it is shown to serve the very same file
//! (ranges, size, and the same bytes at the file's start, middle and end), and it gets none of
//! the download's login, cookies or headers. A gated repository's Hugging Face token is not sent
//! to a mirror either: its requests are refused, it is dropped, and Hugging Face's own address
//! goes on.
//!
//! Options → Sites Logins → Hugging Face mirror writes the choice as one of [`AUTO`],
//! [`HF_MIRROR_NET`], [`HF_MIRROR_COM`], [`AIFASTHUB`] and [`DIRECT`].

use url::Url;

/// Every mirror that serves the same file.
pub const AUTO: u8 = 0;
/// `hf-mirror.net`, which serves large files itself (no `302` back to `huggingface.co`).
pub const HF_MIRROR_NET: u8 = 1;
/// `hf-mirror.com`.
pub const HF_MIRROR_COM: u8 = 2;
/// `aifasthub.com`.
pub const AIFASTHUB: u8 = 3;
/// Hugging Face's own servers only.
pub const DIRECT: u8 = 4;
/// How many choices Options shows.
pub const CHOICES: usize = 5;

/// The mirrors automatic mode tries, the first the one built for large files.
const BASES: [&str; 3] = [
    "https://hf-mirror.net/",
    "https://hf-mirror.com/",
    "https://aifasthub.com/",
];

/// Whether `url` is a file of Hugging Face's own site: a model's or dataset's `resolve`
/// address, `https://huggingface.co/<owner>/<name>/resolve/<revision>/<path>` (or `hf.co`,
/// which redirects there). A repository's page, a `blob` page, another host, an address with a
/// login or a port of its own: none of them.
pub fn is_file(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some_and(|host| {
            matches!(
                host.to_ascii_lowercase().as_str(),
                "huggingface.co" | "www.huggingface.co" | "hf.co"
            )
        })
        && url.path().contains("/resolve/")
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
}

/// `url`'s addresses on the mirrors `mode` asks for: none with [`DIRECT`], the one it names
/// with a fixed choice, and every one with [`AUTO`] (or a value a later version wrote, which
/// this one reads as automatic).
pub fn mirrors(url: &Url, mode: u8) -> Vec<Url> {
    if !is_file(url) {
        return Vec::new();
    }
    match mode {
        DIRECT => Vec::new(),
        HF_MIRROR_NET => at(url, 0),
        HF_MIRROR_COM => at(url, 1),
        AIFASTHUB => at(url, 2),
        _ => BASES.iter().filter_map(|base| on(url, base)).collect(),
    }
}

fn at(url: &Url, mirror: usize) -> Vec<Url> {
    on(url, BASES[mirror]).into_iter().collect()
}

/// The mirror `url` is fetched from instead of `huggingface.co`: the fixed one the mode names,
/// or with [`AUTO`] the first, `hf-mirror.net` (which serves large files itself, without a
/// redirect back to `huggingface.co`). None for [`DIRECT`] and for any other address.
pub fn primary(url: &Url, mode: u8) -> Option<Url> {
    if mode == DIRECT {
        return None;
    }
    mirrors(url, mode).into_iter().next()
}

/// Whether `url` is already on one of Hugging Face's mirrors: a download resumed on one stays
/// on the host it used, whatever the setting says now.
pub fn is_mirror(url: &Url) -> bool {
    url.host_str().is_some_and(|host| {
        matches!(
            host.to_ascii_lowercase().as_str(),
            "hf-mirror.net"
                | "www.hf-mirror.net"
                | "hf-mirror.com"
                | "www.hf-mirror.com"
                | "aifasthub.com"
                | "www.aifasthub.com"
        )
    })
}

/// `url` on the mirror at `base`: its path (repository, revision and file) and its query (a
/// dataset's `?download=true`, say), as they are written in the address, never re-encoded.
fn on(url: &Url, base: &str) -> Option<Url> {
    let tail = &url[url::Position::BeforePath..];
    Url::parse(&format!("{}{tail}", base.trim_end_matches('/'))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn only_hugging_faces_own_file_addresses_are_accelerated() {
        for file in [
            "https://huggingface.co/org/tiny/resolve/main/model.onnx",
            "https://www.huggingface.co/org/tiny/resolve/refs%2Fpr%2F3/a/b.gguf?download=true",
            "https://hf.co/org/tiny/resolve/main/README.md",
            "http://huggingface.co/datasets/org/set/resolve/main/train.parquet",
        ] {
            assert!(is_file(&url(file)), "{file}");
        }
        for other in [
            "https://huggingface.co/org/tiny",
            "https://huggingface.co/org/tiny/tree/main/onnx",
            "https://huggingface.co/org/tiny/blob/main/README.md",
            "https://huggingface.co.evil.example/org/tiny/resolve/main/x",
            "https://example.com/org/tiny/resolve/main/x",
            "https://huggingface.co:8443/org/tiny/resolve/main/x",
            "https://user@huggingface.co/org/tiny/resolve/main/x",
            "ftp://huggingface.co/org/tiny/resolve/main/x",
        ] {
            assert!(!is_file(&url(other)), "{other}");
        }
    }

    #[test]
    fn automatic_mode_offers_every_mirror_and_a_fixed_one_its_own() {
        let file = url("https://huggingface.co/org/tiny/resolve/main/onnx/model.onnx");
        let automatic = mirrors(&file, AUTO);
        assert_eq!(
            automatic.iter().map(Url::as_str).collect::<Vec<_>>(),
            [
                "https://hf-mirror.net/org/tiny/resolve/main/onnx/model.onnx",
                "https://hf-mirror.com/org/tiny/resolve/main/onnx/model.onnx",
                "https://aifasthub.com/org/tiny/resolve/main/onnx/model.onnx",
            ]
        );
        assert_eq!(
            mirrors(&file, HF_MIRROR_NET)
                .iter()
                .map(Url::as_str)
                .collect::<Vec<_>>(),
            ["https://hf-mirror.net/org/tiny/resolve/main/onnx/model.onnx"]
        );
        assert_eq!(
            mirrors(&file, HF_MIRROR_COM)
                .iter()
                .map(Url::as_str)
                .collect::<Vec<_>>(),
            ["https://hf-mirror.com/org/tiny/resolve/main/onnx/model.onnx"]
        );
        assert_eq!(
            mirrors(&file, AIFASTHUB)
                .iter()
                .map(Url::as_str)
                .collect::<Vec<_>>(),
            ["https://aifasthub.com/org/tiny/resolve/main/onnx/model.onnx"]
        );
        assert!(mirrors(&file, DIRECT).is_empty());
        // A value from a later version reads as automatic.
        assert_eq!(mirrors(&file, 9), automatic);
    }

    #[test]
    fn a_mirror_keeps_the_path_and_query_as_written() {
        let file = url(
            "https://huggingface.co/datasets/org/set/resolve/refs%2Fpr%2F3/data/a%20b.parquet?download=true",
        );
        assert_eq!(
            mirrors(&file, HF_MIRROR_NET)[0].as_str(),
            "https://hf-mirror.net/datasets/org/set/resolve/refs%2Fpr%2F3/data/a%20b.parquet?download=true"
        );
    }

    #[test]
    fn other_addresses_have_no_mirrors() {
        let page = url("https://huggingface.co/org/tiny");
        assert!(mirrors(&page, AUTO).is_empty());
        let github = url("https://github.com/org/repo/releases/download/v1/a.zip");
        assert!(mirrors(&github, AUTO).is_empty());
    }

    #[test]
    fn automatic_and_fixed_modes_pick_the_mirror_to_fetch_from() {
        let file = url(
            "https://huggingface.co/SC117/Qwen4-35B-A3B-abliterated-UD-GGUF/resolve/main/UD-IQ3_S/Qwen4-35B-A3B-abliterated-UD-IQ3_S-00001-of-00002.gguf?download=true",
        );
        assert_eq!(
            primary(&file, AUTO).unwrap().as_str(),
            "https://hf-mirror.net/SC117/Qwen4-35B-A3B-abliterated-UD-GGUF/resolve/main/UD-IQ3_S/Qwen4-35B-A3B-abliterated-UD-IQ3_S-00001-of-00002.gguf?download=true"
        );
        assert_eq!(
            primary(&file, HF_MIRROR_COM).unwrap().host_str(),
            Some("hf-mirror.com")
        );
        assert_eq!(
            primary(&file, AIFASTHUB).unwrap().host_str(),
            Some("aifasthub.com")
        );
        assert!(primary(&file, DIRECT).is_none());
        assert!(primary(&url("https://huggingface.co/org/tiny"), AUTO).is_none());
        for mirror in ["hf-mirror.net", "hf-mirror.com", "aifasthub.com"] {
            assert!(is_mirror(&url(&format!("https://{mirror}/a/b"))));
        }
        assert!(!is_mirror(&url("https://huggingface.co/a/b")));
        assert!(!is_mirror(&url("https://hf-mirror.net.evil.test/a/b")));
    }
}
