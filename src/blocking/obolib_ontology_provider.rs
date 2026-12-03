use crate::Version;
use crate::error::OntologyRegistryError;
use crate::traits::OntologyProviding;
use reqwest::blocking::Client;
use std::io::{Cursor, Read};
use std::time::Duration;

const USER_AGENT: &str = concat!(
    "Mozilla/5.0 (compatible; ontology-registry/",
    env!("CARGO_PKG_VERSION"),
    ")"
);

/// Downloads ontology files through the OBO Library PURL service.
///
/// URLs are tried in order and the first successful response wins:
///
/// * [`Version::Latest`]
///   1. `{base}/{file_name}` (the canonical product PURL, e.g. `obo/hp.obo`; every OBO
///      Foundry ontology registers one for its OWL file, and most for their other products)
///   2. `{base}/{id}/{file_name}`
/// * [`Version::Declared`]
///   1. `{base}/{id}/releases/{version}/{file_name}`
///   2. `{base}/{id}/{version}/{file_name}`
///
/// A candidate that fails for any reason (404, other HTTP errors, network errors, or an
/// HTML error page served with status 200) is skipped and the next one is tried; the
/// error lists every attempt if all of them fail.
#[derive(Debug, Clone)]
pub struct OboLibraryProvider {
    base_url: String,
    client: Client,
}

impl Default for OboLibraryProvider {
    fn default() -> Self {
        OboLibraryProvider::new("https://purl.obolibrary.org/obo")
    }
}

impl OboLibraryProvider {
    /// Creates a provider for `base_url` with a client suited to large downloads.
    pub fn new(base_url: impl Into<String>) -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(30))
            // applies to the response headers and to each read of the body, not the whole
            // transfer; some ontology hosts are slow to start streaming large files
            .timeout(Duration::from_secs(300))
            .build()
            .expect("Failed to build HTTP client");
        Self::with_client(base_url, client)
    }

    /// Creates a provider that uses a caller-configured HTTP client (proxies, timeouts, ...).
    pub fn with_client(base_url: impl Into<String>, client: Client) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        OboLibraryProvider { base_url, client }
    }

    /// The URLs [`OntologyProviding::provide_ontology`] tries, in order.
    pub fn candidate_urls(
        &self,
        ontology_id: &str,
        file_name: &str,
        version: &Version,
    ) -> Vec<String> {
        let base = &self.base_url;
        match version {
            Version::Latest => vec![
                format!("{base}/{file_name}"),
                format!("{base}/{ontology_id}/{file_name}"),
            ],
            Version::Declared(v) => vec![
                format!("{base}/{ontology_id}/releases/{v}/{file_name}"),
                format!("{base}/{ontology_id}/{v}/{file_name}"),
            ],
        }
    }
}

/// Reads up to `n` bytes from the start of `reader`.
fn read_prefix(reader: &mut impl Read, n: usize) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(n);
    reader.take(n as u64).read_to_end(&mut buf)?;
    Ok(buf)
}

/// Ontology files never start with an HTML document; hosts such as GitHub answer some
/// missing files with an HTML page and status 200.
fn looks_like_html(prefix: &[u8]) -> bool {
    let text = String::from_utf8_lossy(prefix);
    let t = text
        .trim_start_matches('\u{feff}')
        .trim_start()
        .to_ascii_lowercase();
    t.starts_with("<!doctype html") || t.starts_with("<html")
}

impl OntologyProviding for OboLibraryProvider {
    fn provide_ontology(
        &self,
        ontology_id: &str,
        file_name: &str,
        version: &Version,
    ) -> Result<impl Read, OntologyRegistryError> {
        let urls = self.candidate_urls(ontology_id, file_name, version);
        let mut attempts = Vec::with_capacity(urls.len());

        for url in &urls {
            let mut response = match self.client.get(url).send() {
                Ok(r) => r,
                Err(err) => {
                    attempts.push(format!("{url}: network error: {err}"));
                    continue;
                }
            };
            if !response.status().is_success() {
                attempts.push(format!("{url}: HTTP {}", response.status()));
                continue;
            }
            let prefix = match read_prefix(&mut response, 512) {
                Ok(p) => p,
                Err(err) => {
                    attempts.push(format!("{url}: read error: {err}"));
                    continue;
                }
            };
            if prefix.is_empty() {
                attempts.push(format!("{url}: empty response"));
                continue;
            }
            if looks_like_html(&prefix) {
                attempts.push(format!(
                    "{url}: got an HTML page instead of an ontology file"
                ));
                continue;
            }
            return Ok(Cursor::new(prefix).chain(response));
        }

        Err(OntologyRegistryError::ProvidingOntology {
            reason: format!(
                "No download for '{file_name}' (version {version}) after {} attempts: {}",
                attempts.len(),
                attempts.join("; ")
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::OntologyProviding;
    use mockito::Server;

    #[test]
    fn test_provide_ontology_latest_success() {
        let mut server = Server::new();

        let ontology_ontology_id = "go";
        let file_name = "go.owl";
        let expected_body = "OWL Content";

        let mock = server
            .mock("GET", "/go/releases/2023-01-01/go.owl")
            .with_status(200)
            .with_header("content-type", "text/plain")
            .with_body(expected_body)
            .create();

        let provider = OboLibraryProvider::new(server.url());

        let version = Version::from("2023-01-01");

        let mut result = provider
            .provide_ontology(ontology_ontology_id, file_name, &version)
            .unwrap();

        mock.assert();
        let mut buffer = String::new();
        let _ = result.read_to_string(&mut buffer).unwrap();

        assert_eq!(buffer, expected_body);
    }

    #[test]
    fn test_provide_ontology_specific_version_success() {
        let mut server = Server::new();

        let ontology_ontology_id = "go";
        let file_name = "go.owl";
        let expected_body = "Versioned Content";

        let expected_path = format!(
            "/{}/releases/{}/{}",
            ontology_ontology_id, "2023-01-01", file_name
        );

        let mock = server
            .mock("GET", expected_path.as_str())
            .with_status(200)
            .with_body(expected_body)
            .create();

        let provider = OboLibraryProvider::new(server.url());

        let version = Version::from("2023-01-01");

        let mut result = provider
            .provide_ontology(ontology_ontology_id, file_name, &version)
            .unwrap();

        mock.assert();
        let mut buffer = String::new();
        let _ = result.read_to_string(&mut buffer).unwrap();

        assert_eq!(buffer, expected_body);
    }

    #[test]
    fn test_provide_ontology_server_error() {
        let mut server = Server::new();

        let mock = server
            .mock("GET", "/go/releases/2023-01-01/go.owl")
            .with_status(404)
            .create();

        let provider = OboLibraryProvider::new(server.url());

        let version = Version::from("2023-01-01");

        let result = provider.provide_ontology("go", "go.owl", &version);

        mock.assert();
        assert!(result.is_err());

        match result {
            Err(OntologyRegistryError::ProvidingOntology { reason }) => {
                assert!(!reason.is_empty());
            }
            _ => panic!("Wrong error type returned"),
        }
    }

    fn read_all(mut r: impl Read) -> String {
        let mut s = String::new();
        r.read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn test_latest_uses_canonical_product_purl() {
        let mut server = Server::new();
        let mock = server
            .mock("GET", "/hp.obo")
            .with_status(200)
            .with_body("format-version: 1.2")
            .create();

        let provider = OboLibraryProvider::new(server.url());
        let reader = provider
            .provide_ontology("hp", "hp.obo", &Version::Latest)
            .unwrap();

        mock.assert();
        assert_eq!(read_all(reader), "format-version: 1.2");
    }

    #[test]
    fn test_latest_falls_back_to_project_path() {
        let mut server = Server::new();
        let _canonical = server.mock("GET", "/uo.json").with_status(404).create();
        let fallback = server
            .mock("GET", "/uo/uo.json")
            .with_status(200)
            .with_body("{}")
            .create();

        let provider = OboLibraryProvider::new(format!("{}/", server.url()));
        let reader = provider
            .provide_ontology("uo", "uo.json", &Version::Latest)
            .unwrap();

        fallback.assert();
        assert_eq!(read_all(reader), "{}");
    }

    #[test]
    fn test_non_404_error_does_not_stop_the_search() {
        let mut server = Server::new();
        let _first = server
            .mock("GET", "/go/releases/2024-01-01/go.owl")
            .with_status(500)
            .create();
        let second = server
            .mock("GET", "/go/2024-01-01/go.owl")
            .with_status(200)
            .with_body("<?xml version=\"1.0\"?>")
            .create();

        let provider = OboLibraryProvider::new(server.url());
        let version = Version::from("2024-01-01");
        let reader = provider.provide_ontology("go", "go.owl", &version).unwrap();

        second.assert();
        assert_eq!(read_all(reader), "<?xml version=\"1.0\"?>");
    }

    #[test]
    fn test_html_page_is_rejected() {
        let mut server = Server::new();
        let _canonical = server
            .mock("GET", "/apo.owl")
            .with_status(200)
            .with_body("<!DOCTYPE html><html><body>Not Found</body></html>")
            .create();
        let _project = server.mock("GET", "/apo/apo.owl").with_status(404).create();

        let provider = OboLibraryProvider::new(server.url());
        let err = match provider.provide_ontology("apo", "apo.owl", &Version::Latest) {
            Ok(_) => panic!("HTML must not be accepted as an ontology"),
            Err(e) => e.to_string(),
        };
        assert!(err.contains("HTML"), "{err}");
        assert!(err.contains("404"), "{err}");
    }

    #[test]
    fn test_large_body_is_streamed_intact() {
        let mut server = Server::new();
        let body: String = "format-version: 1.2\n".repeat(10_000);
        let _m = server
            .mock("GET", "/big.obo")
            .with_status(200)
            .with_body(body.clone())
            .create();

        let provider = OboLibraryProvider::new(server.url());
        let reader = provider
            .provide_ontology("big", "big.obo", &Version::Latest)
            .unwrap();
        assert_eq!(read_all(reader), body);
    }
}
