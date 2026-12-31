//! estate_bridge: a thin integration between docs-search and the estate's
//! `estate-index` symbol index (`~/.cache/estate-index/index.json.gz`).
//!
//! estate-index maps `symbol -> [[repo, path, line], …]` (gzipped JSON).
//! This example converts each symbol entry into one docs-search document
//! — the term soup of symbol + repo + path — builds a real index through
//! the public `IndexBuilder` API, and answers a BM25 query through
//! `Index::query`, mapping doc ids back to (symbol, repo, path, line)
//! sites. This proves the library path end-to-end: docs-search ingests
//! the estate symbol corpus and ranks it.
//!
//! Usage: `cargo run --example estate_bridge -- <index.json.gz> <query> [max-symbols]`
//! (`max-symbols` caps ingestion for quick demos; the default indexes all.)

use docs_search::{Index, IndexBuilder};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;

const DEFAULT_MAX_SYMBOLS: usize = 20_000;
const TOP_HITS: usize = 10;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: estate_bridge <index.json.gz> <query> [max-symbols]";
    let path = args.next().ok_or(usage)?;
    let query = args.next().ok_or(usage)?;
    let max_symbols = args
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(DEFAULT_MAX_SYMBOLS);

    // estate-index payload: {symbol: [[repo, path, line], …]}.
    let reader = flate2::read::GzDecoder::new(File::open(&path)?);
    let symbols: BTreeMap<String, Vec<(String, String, u64)>> =
        serde_json::from_reader(reader)?;

    // Convert: one doc per symbol, text = symbol + repo + path (the
    // crate's own tokenizer splits and lowercases the term soup).
    let mut builder = IndexBuilder::new();
    let mut catalog: Vec<(String, String, String, u64)> = Vec::new();
    for (symbol, sites) in &symbols {
        if catalog.len() >= max_symbols {
            break;
        }
        if let Some((repo, path, line)) = sites.first() {
            builder.add_doc(&format!("{symbol} {repo} {path}"));
            catalog.push((symbol.clone(), repo.clone(), path.clone(), *line));
        }
    }

    let bytes = builder.build()?;
    let index = Index::from_bytes(&bytes)?;
    let hits = index.query(&query, TOP_HITS);

    println!(
        "docs-search BM25 over {} estate-index symbols ({} docs indexed): query {query:?}",
        catalog.len(),
        index.len(),
    );
    for hit in &hits {
        let doc = usize::try_from(hit.doc).unwrap_or(usize::MAX);
        if let Some((symbol, repo, path, line)) = catalog.get(doc) {
            println!("  score {:8.4}  {symbol}  {repo}/{path}:{line}", hit.score);
        }
    }
    if hits.is_empty() {
        println!("  (no matches — queries are boolean AND)");
    }
    Ok(())
}
