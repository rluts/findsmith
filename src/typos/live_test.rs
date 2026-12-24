//! Compares typo fixing with AutoWikiBrowser's own code running on .NET.
//!
//! Needs network access, the .NET SDK 10 or later (`dotnet` on `PATH`, or its path in
//! `DOTNET`), and the AWB source in `autowikibrowser-code-r13046-AWB/` (or the
//! path of `RegExTypoFix.cs` in `AWB_TYPO_FIX`). Run with:
//!
//! ```sh
//! cargo test --release live_typos_match_awb -- --ignored --nocapture
//! ```
//!
//! What each side made of every misspelling is saved to
//! `target/awb-typos/results.tsv`.

use std::{env, fs, path::Path, process::Command, time::Instant};

use serde::Deserialize;

use super::{TypoList, TypoSite, parse_typo_list};

const TYPO_LIST_URL: &str =
    "https://en.wikipedia.org/w/index.php?title=Wikipedia:AutoWikiBrowser/Typos&action=raw";
const MISSPELLINGS_URL: &str = "https://en.wikipedia.org/w/index.php?title=Wikipedia:Lists_of_common_misspellings/For_machines&action=raw";
const AWB_TYPO_FIX: &str = "autowikibrowser-code-r13046-AWB/WikiFunctions/Parse/RegExTypoFix.cs";
const MAX_REPORTED: usize = 40;

#[derive(Debug, Deserialize)]
struct AwbResult {
    load_seconds: f64,
    fix_seconds: f64,
    rules: usize,
    text: String,
    summary: String,
    stats: Vec<AwbStat>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct AwbStat {
    find: String,
    total: usize,
    self_matches: usize,
}

async fn download(client: &reqwest::Client, url: &str) -> String {
    client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .unwrap_or_else(|error| panic!("{url}: {error}"))
        .text()
        .await
        .unwrap()
}

/// Parses `wrong->right` or `wrong->right, other right` lines.
fn parse_misspellings(page: &str) -> Vec<(&str, Vec<&str>)> {
    page.lines()
        .filter_map(|line| line.trim().split_once("->"))
        .filter(|(wrong, _)| !wrong.is_empty() && !wrong.contains(['<', '=', '[']))
        .map(|(wrong, right)| (wrong, right.split(',').map(str::trim).collect()))
        .collect()
}

fn sentence(word: &str) -> String {
    format!("It was {word} here, and The {word} thing.")
}

/// The word that `line`, a corrected [`sentence`], now has; the whole line if a
/// rule changed the words around it.
fn corrected_word(line: &str) -> &str {
    line.strip_prefix("It was ")
        .and_then(|rest| rest.split_once(" here, and The "))
        .map_or(line, |(word, _)| word)
}

fn correctness(line: &str, wrong: &str, right: &[&str]) -> &'static str {
    if right.iter().any(|right| line == sentence(right)) {
        "correct"
    } else if line == sentence(wrong) {
        "unchanged"
    } else {
        "other"
    }
}

/// One row per misspelling, with what AWB and FindSmith made of it.
fn results_table(misspellings: &[(&str, Vec<&str>)], awb: &[&str], ours: &[&str]) -> String {
    let mut table =
        "misspelling\tlisted corrections\tAWB\tAWB result\tFindSmith\tFindSmith result\tsame\n"
            .to_owned();
    for (((wrong, right), awb), ours) in misspellings.iter().zip(awb).zip(ours) {
        table.push_str(&format!(
            "{wrong}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            right.join(", "),
            corrected_word(awb),
            correctness(awb, wrong, right),
            corrected_word(ours),
            correctness(ours, wrong, right),
            if awb == ours { "yes" } else { "no" },
        ));
    }
    table
}

fn dotnet(directory: &Path, awb_source: &Path, arguments: &[&str]) -> String {
    let output = Command::new(env::var_os("DOTNET").unwrap_or_else(|| "dotnet".into()))
        .args(arguments)
        .current_dir(directory)
        .env("AwbTypoFix", awb_source)
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_NOLOGO", "1")
        .output()
        .expect("the .NET SDK should be installed, or DOTNET set to its path");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "dotnet failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

fn run_awb(directory: &Path) -> AwbResult {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = env::var_os("AWB_TYPO_FIX").map_or_else(|| root.join(AWB_TYPO_FIX), Into::into);
    assert!(source.is_file(), "AWB source not found: {source:?}");
    // Build outside the source tree, so that bin/ and obj/ stay in target/.
    for file in ["awb_typos.csproj", "Program.cs", "Stubs.cs"] {
        fs::copy(
            root.join("tests/awb_typos").join(file),
            directory.join(file),
        )
        .unwrap();
    }
    let started = Instant::now();
    dotnet(directory, &source, &["build", "-c", "Release", "-o", "out"]);
    println!("AWB build: {:.2?}", started.elapsed());
    let stdout = dotnet(
        directory,
        &source,
        &["out/awb_typos.dll", "typos.txt", "text.txt"],
    );
    serde_json::from_str(&stdout).unwrap_or_else(|error| panic!("{error}:\n{stdout}"))
}

#[tokio::test]
#[ignore = "needs network access, the .NET SDK, and the AWB source"]
async fn live_typos_match_awb() {
    let client = reqwest::Client::builder()
        .user_agent("typo-list-live-test/1.0")
        .build()
        .unwrap();
    let (typo_page, misspellings_page) = tokio::join!(
        download(&client, TYPO_LIST_URL),
        download(&client, MISSPELLINGS_URL)
    );
    let misspellings = parse_misspellings(&misspellings_page);
    assert!(misspellings.len() > 1000, "misspellings page has changed");
    let text = misspellings
        .iter()
        .map(|(wrong, _)| sentence(wrong))
        .collect::<Vec<_>>()
        .join("\n");

    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/awb-typos");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("typos.txt"), &typo_page).unwrap();
    fs::write(directory.join("text.txt"), &text).unwrap();

    // One after the other, so that they do not compete for the CPU.
    let awb = run_awb(&directory);
    let started = Instant::now();
    let typos = TypoList::compile(&parse_typo_list(&typo_page), TypoSite::default());
    let load_time = started.elapsed();
    let started = Instant::now();
    let ours = typos.fix(&text, "Sample").unwrap();
    let fix_time = started.elapsed();
    println!(
        "AWB on .NET: rules loaded in {:.2}s, text fixed in {:.2}s",
        awb.load_seconds, awb.fix_seconds
    );
    println!(
        "FindSmith:   rules loaded in {:.2}s, text fixed in {:.2}s",
        load_time.as_secs_f64(),
        fix_time.as_secs_f64()
    );

    let our_lines: Vec<_> = ours.text.lines().collect();
    let awb_lines: Vec<_> = awb.text.lines().collect();
    assert_eq!(our_lines.len(), misspellings.len());
    assert_eq!(awb_lines.len(), misspellings.len());
    let results = directory.join("results.tsv");
    fs::write(
        &results,
        results_table(&misspellings, &awb_lines, &our_lines),
    )
    .unwrap();
    println!("Results per misspelling: {}", results.display());
    let count =
        |right: &dyn Fn(usize) -> bool| (0..misspellings.len()).filter(|&i| right(i)).count();
    println!(
        "{} rules, {} misspellings: {} changed, {} of them to a listed correction",
        typos.len(),
        misspellings.len(),
        count(&|i| our_lines[i] != sentence(misspellings[i].0)),
        count(&|i| misspellings[i]
            .1
            .iter()
            .any(|right| our_lines[i] == sentence(right))),
    );

    let mut differences = Vec::new();
    for ((ours, awb), (wrong, _)) in our_lines.iter().zip(&awb_lines).zip(&misspellings) {
        if ours != awb {
            differences.push(format!("{wrong}\n  AWB:       {awb}\n  FindSmith: {ours}"));
        }
    }
    for error in &ours.errors {
        differences.push(format!("rule skipped by FindSmith: {error}"));
    }
    let our_stats: Vec<_> = ours
        .stats
        .into_iter()
        .map(|stat| AwbStat {
            find: stat.find,
            total: stat.total,
            self_matches: stat.self_matches,
        })
        .collect();
    for stat in our_stats.iter().filter(|stat| !awb.stats.contains(stat)) {
        differences.push(format!("only in FindSmith: {stat:?}"));
    }
    for stat in awb.stats.iter().filter(|stat| !our_stats.contains(stat)) {
        differences.push(format!("only in AWB: {stat:?}"));
    }
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences[..differences.len().min(MAX_REPORTED)].join("\n")
    );
    assert_eq!(typos.problems(), []);
    assert_eq!(typos.len(), awb.rules);
    assert_eq!(ours.summary, awb.summary);
}
