//! Measures how many OBO Foundry ontologies the `OboLibraryProvider` can download.
//!
//! For every active ontology in the OBO Foundry registry and every requested format, this
//! asks the provider for the latest file, reads its first 64 KiB, and reports whether a
//! version could be read from it. Nothing is written to disk.
//!
//! ```sh
//! cargo run --release --example obo_coverage                 # owl, obo and json
//! cargo run --release --example obo_coverage -- owl          # one format
//! cargo run --release --example obo_coverage -- owl,obo 16   # formats and thread count
//! ```
//!
//! Environment variables:
//! * `OBO_REGISTRY` – URL or local path of `ontologies.jsonld` (default: obofoundry.org)
//! * `OBO_BASE_URL` – PURL base passed to the provider (default: `https://purl.obolibrary.org/obo`)
//!
//! Note: OBO and JSON are optional products in the OBO Foundry; many ontologies publish
//! only OWL, so a failure there usually means the format does not exist.

use ontology_registry::version_detection::detect_version;
use ontology_registry::{FileType, OboLibraryProvider, OntologyProviding, Version};
use serde::Deserialize;
use std::io::Read;
use std::sync::Mutex;

const REGISTRY_URL: &str = "https://obofoundry.org/registry/ontologies.jsonld";

#[derive(Deserialize)]
struct Registry {
    ontologies: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    activity_status: Option<String>,
}

enum Outcome {
    Ok(Option<String>),
    Failed(String),
}

fn probe(provider: &OboLibraryProvider, id: &str, file_type: FileType) -> Outcome {
    let file_name = format!("{id}{}", file_type.as_file_ending());
    match provider.provide_ontology(id, &file_name, &Version::Latest) {
        Ok(reader) => {
            let mut header = Vec::new();
            match reader.take(64 * 1024).read_to_end(&mut header) {
                Ok(_) => Outcome::Ok(detect_version(&header)),
                Err(e) => Outcome::Failed(format!("read error: {e}")),
            }
        }
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let formats: Vec<FileType> = args
        .next()
        .unwrap_or_else(|| "owl,obo,json".to_string())
        .split(',')
        .map(|f| match f.trim() {
            "owl" => Ok(FileType::Owl),
            "obo" => Ok(FileType::Obo),
            "json" => Ok(FileType::Json),
            other => Err(format!("unknown format {other:?}; use owl, obo, json")),
        })
        .collect::<Result<_, _>>()?;
    let threads: usize = args.next().map(|t| t.parse()).transpose()?.unwrap_or(8);

    let source = std::env::var("OBO_REGISTRY").unwrap_or_else(|_| REGISTRY_URL.to_string());
    let registry: Registry = if source.starts_with("http") {
        reqwest::blocking::get(&source)?.json()?
    } else {
        let text = std::fs::read_to_string(&source)?;
        serde_json::from_str(&text)?
    };
    let ids: Vec<String> = registry
        .ontologies
        .into_iter()
        .filter(|o| o.activity_status.as_deref() == Some("active"))
        .map(|o| o.id)
        .collect();
    eprintln!("{} active ontologies, formats {formats:?}", ids.len());

    let jobs: Mutex<Vec<(String, FileType)>> = Mutex::new(
        ids.iter()
            .flat_map(|id| formats.iter().map(move |f| (id.clone(), *f)))
            .collect(),
    );
    let results = Mutex::new(Vec::new());
    let provider = match std::env::var("OBO_BASE_URL") {
        Ok(base) => OboLibraryProvider::new(base),
        Err(_) => OboLibraryProvider::default(),
    };

    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| {
                while let Some((id, file_type)) = jobs.lock().unwrap().pop() {
                    let outcome = probe(&provider, &id, file_type);
                    match &outcome {
                        Outcome::Ok(v) => eprintln!(
                            "ok    {id}{} (version {})",
                            file_type.as_file_ending(),
                            v.as_deref().unwrap_or("?")
                        ),
                        Outcome::Failed(_) => {
                            eprintln!("FAIL  {id}{}", file_type.as_file_ending())
                        }
                    }
                    results.lock().unwrap().push((id, file_type, outcome));
                }
            });
        }
    });

    let mut results = results.into_inner().unwrap();
    results.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));

    println!("\nFailures:");
    for (id, file_type, outcome) in &results {
        if let Outcome::Failed(reason) = outcome {
            println!("  {id}{}: {reason}", file_type.as_file_ending());
        }
    }

    println!("\nSummary ({} active ontologies):", ids.len());
    for file_type in &formats {
        let of_type: Vec<_> = results.iter().filter(|r| r.1 == *file_type).collect();
        let ok = of_type
            .iter()
            .filter(|r| matches!(r.2, Outcome::Ok(_)))
            .count();
        let versioned = of_type
            .iter()
            .filter(|r| matches!(r.2, Outcome::Ok(Some(_))))
            .count();
        println!(
            "  {:5} {ok:>4}/{} downloadable ({:.1}%), version detected for {versioned}",
            file_type.as_file_ending(),
            of_type.len(),
            100.0 * ok as f64 / of_type.len().max(1) as f64,
        );
    }
    let any_ok = ids
        .iter()
        .filter(|id| {
            results
                .iter()
                .any(|r| &r.0 == *id && matches!(r.2, Outcome::Ok(_)))
        })
        .count();
    println!(
        "  any format: {any_ok}/{} ({:.1}%)",
        ids.len(),
        100.0 * any_ok as f64 / ids.len().max(1) as f64
    );
    Ok(())
}
