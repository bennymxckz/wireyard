//! Checks that the book matches the engine: every circuit in it loads and
//! settles, and the parts page is what the rules generate.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use wireyard_core::catalog::{Category, Confidence, ParamSpec};
use wireyard_core::{Catalog, CircuitFile, Simulation};

fn circuits(markdown: &str) -> Vec<&str> {
    markdown
        .split("```toml\n")
        .skip(1)
        .filter_map(|block| block.split_once("```").map(|(code, _)| code))
        .filter(|code| code.starts_with("format = "))
        .collect()
}

#[test]
fn book_circuits_run() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src");
    let mut checked = 0;
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let markdown = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        for code in circuits(&markdown) {
            let file =
                CircuitFile::from_toml(code).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut sim = Simulation::new(&file.circuit, Catalog::vanilla())
                .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
            sim.settle(1_000).unwrap();
            checked += 1;
        }
    }
    assert!(checked > 0, "no circuits found in the book");
}

#[test]
fn power_example_matches_its_description() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/power.md");
    let markdown = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let file = CircuitFile::from_toml(circuits(&markdown)[0]).unwrap();
    let mut sim = Simulation::new(&file.circuit, Catalog::vanilla()).unwrap();
    sim.settle(1_000).unwrap();

    let input = |port: &str| sim.input(&port.parse().unwrap()).unwrap();
    assert_eq!(input("furnace.in"), 3);
    assert_eq!(input("light.in"), 17);
    assert_eq!(input("heater.in"), 15);
    assert_eq!(sim.is_on("furnace"), Some(true));
    assert_eq!(sim.is_on("heater"), Some(true));
}

/// The parts page is generated from the rules, so it can't fall behind them.
/// Run with `UPDATE_BOOK=1` to rewrite it after changing the rules.
#[test]
fn parts_page_matches_the_rules() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/parts.md");
    let page = parts_page(Catalog::vanilla());
    if std::env::var_os("UPDATE_BOOK").is_some() {
        fs::write(&path, page).unwrap();
        return;
    }
    let current = fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        current == page,
        "book/src/parts.md is out of date; run `UPDATE_BOOK=1 cargo test --test book`"
    );
}

fn parts_page(catalog: &Catalog) -> String {
    let mut page = format!(
        "# Parts\n\n\
         Every part you can use, from the `{}` rules. This page is generated from\n\
         [`rules/vanilla.toml`]({RULES}); edit that and run\n\
         `UPDATE_BOOK=1 cargo test --test book` to update it.\n\n\
         *Confidence* says how sure we are of a part's numbers: **verified** means checked in game,\n\
         **sourced** means taken from patch notes, the official wiki or a well-maintained\n\
         community reference, and **unverified** means sources disagree or there's only one.\n",
        catalog.ruleset()
    );
    for (category, title) in [
        (Category::Source, "Sources"),
        (Category::Distribution, "Distribution"),
        (Category::Logic, "Logic"),
        (Category::Consumer, "Consumers"),
    ] {
        let _ = write!(
            page,
            "\n## {title}\n\n\
             | Part | Type | Inputs | Outputs | Power | Settings | Confidence | Notes |\n\
             |---|---|---|---|---|---|---|---|\n"
        );
        for (key, part) in catalog
            .iter()
            .filter(|(_, p)| p.category == category && !p.unlisted)
        {
            let power = match (part.battery, part.consumption) {
                (Some(b), _) => format!("gives {} rW, holds {} rW·min", b.output, b.capacity),
                (None, 0) => String::new(),
                (None, uses) => format!("uses {uses} rW"),
            };
            let confidence = match &part.source {
                Some(url) => format!("[{}]({url})", confidence(part.confidence)),
                None => confidence(part.confidence).to_owned(),
            };
            let _ = writeln!(
                page,
                "| {} | `{key}` | {} | {} | {power} | {} | {confidence} | {} |",
                part.name,
                ports(&part.inputs),
                ports(&part.outputs),
                settings(&part.params),
                part.notes.as_deref().unwrap_or("").replace('|', "\\|"),
            );
        }
    }
    page
}

const RULES: &str =
    "https://github.com/bennymxckz/wireyard/blob/main/crates/wireyard-core/rules/vanilla.toml";

fn ports(ports: &[String]) -> String {
    ports
        .iter()
        .map(|p| format!("`{p}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn settings(params: &BTreeMap<String, ParamSpec>) -> String {
    params
        .iter()
        .map(|(name, spec)| {
            let range = match (spec.min, spec.max) {
                (Some(min), Some(max)) => format!("{min}–{max}"),
                (Some(min), None) => format!("at least {min}"),
                (None, Some(max)) => format!("at most {max}"),
                (None, None) => String::new(),
            };
            let default = spec.default.map(|d| format!("default {d}"));
            let detail = [default, Some(range).filter(|r| !r.is_empty())]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", ");
            let mut setting = if detail.is_empty() {
                format!("`{name}`")
            } else {
                format!("`{name}` ({detail})")
            };
            for (value, choice) in (spec.min.unwrap_or(0)..).zip(&spec.choices) {
                setting += &format!("<br>{value}: {}", choice.name);
                if let Some(example) = &choice.example {
                    setting += &format!(" ({example})");
                }
            }
            setting
        })
        .collect::<Vec<_>>()
        .join("<br>")
}

fn confidence(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::Verified => "verified",
        Confidence::Sourced => "sourced",
        Confidence::Unverified => "unverified",
    }
}
