use anyhow::Result;
use powerup_core::remote::fetch_index;
use powerup_core::{ListedPowerup, Store};
use serde_json::json;

use crate::cli::KindArg;
use crate::style::Printer;
use crate::util;

pub struct SearchOptions<'a> {
    pub query: &'a str,
    pub registry: Option<&'a str>,
    pub limit: usize,
    pub category: Option<&'a str>,
    pub tag: Option<&'a str>,
    pub kind: Option<KindArg>,
}

pub async fn run(
    store: &Store,
    options: SearchOptions<'_>,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let Some(url) = options.registry else {
        return local(store, &options, printer, json_output);
    };
    let index = fetch_index(url).await?;
    let results: Vec<_> = index
        .search(options.query)
        .into_iter()
        .take(options.limit)
        .collect();

    if json_output {
        util::print_json(&json!({
            "source": "registry",
            "registry": url,
            "name": index.name,
            "query": options.query,
            "count": results.len(),
            "results": results.iter().map(|entry| json!({
                "name": entry.name,
                "version": entry.version,
                "description": entry.description,
                "tags": entry.tags,
                "download": entry.download,
                "sha256": entry.sha256,
                "signature": entry.signature,
                "publicKey": entry.public_key,
            })).collect::<Vec<_>>(),
        }))?;
        return Ok(0);
    }

    let title = if index.name.is_empty() {
        url
    } else {
        &index.name
    };
    if results.is_empty() {
        outln!(
            "{} no powerups matched `{}` in {title}",
            printer.sparkle(),
            options.query
        );
        return Ok(0);
    }
    outln!(
        "{} {} result(s) from {}",
        printer.sparkle(),
        results.len(),
        printer.accent_bold(title)
    );
    for entry in results {
        outln!(
            "  {} {} {}",
            printer.accent_bold(&entry.name),
            printer.dim(&entry.version),
            entry.description
        );
        if !entry.tags.is_empty() {
            outln!("    {} {}", printer.bold("tags:"), entry.tags.join(", "));
        }
        outln!(
            "    {} powerup install {} --registry {}",
            printer.bold("install:"),
            entry.name,
            url
        );
    }
    Ok(0)
}

fn local(
    store: &Store,
    options: &SearchOptions<'_>,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let discovery = store.discover()?;
    let query = options.query.trim().to_ascii_lowercase();
    let results: Vec<&ListedPowerup> = discovery
        .powerups
        .iter()
        .filter(|listed| {
            (query.is_empty()
                || listed.name().to_ascii_lowercase().contains(&query)
                || listed.description().to_ascii_lowercase().contains(&query)
                || listed
                    .powerup
                    .tags()
                    .iter()
                    .any(|tag| tag.to_ascii_lowercase().contains(&query))
                || listed
                    .powerup
                    .category()
                    .to_ascii_lowercase()
                    .contains(&query))
                && options.category.is_none_or(|category| {
                    listed
                        .powerup
                        .category()
                        .eq_ignore_ascii_case(category.trim())
                })
                && options.tag.is_none_or(|tag| {
                    listed
                        .powerup
                        .tags()
                        .iter()
                        .any(|candidate| candidate.eq_ignore_ascii_case(tag.trim()))
                })
                && options
                    .kind
                    .is_none_or(|kind| listed.powerup.manifest().kind.as_str() == kind.label())
        })
        .take(options.limit)
        .collect();

    if json_output {
        util::print_json(&json!({
            "source": "local",
            "registry": null,
            "query": options.query,
            "count": results.len(),
            "results": results.iter().map(|listed| json!({
                "name": listed.name(),
                "version": listed.version(),
                "description": listed.description(),
                "category": listed.powerup.category(),
                "tags": listed.powerup.tags(),
                "kind": listed.powerup.manifest().kind.as_str(),
                "scope": listed.scope.label(),
                "path": listed.path().display().to_string(),
                "docPath": listed.powerup.doc_path().display().to_string(),
            })).collect::<Vec<_>>(),
            "problems": discovery.problems.iter().map(|problem| json!({
                "path": problem.path.display().to_string(),
                "scope": problem.scope.label(),
                "error": problem.error.to_string(),
            })).collect::<Vec<_>>(),
        }))?;
        return Ok(0);
    }

    if results.is_empty() {
        outln!(
            "{} no powerups matched `{query}` in the local catalog",
            printer.sparkle()
        );
        return Ok(0);
    }
    let label = if query.is_empty() {
        "all powerups".to_owned()
    } else {
        format!("`{query}`")
    };
    outln!(
        "{} {} local result(s) for {}",
        printer.sparkle(),
        results.len(),
        printer.accent_bold(label)
    );
    for listed in results {
        outln!(
            "  {} {}  {:<10}  {}",
            printer.accent_bold(listed.name()),
            printer.dim(listed.version()),
            listed.powerup.manifest().kind.as_str(),
            listed.description()
        );
        outln!(
            "    {} {}  {} {}",
            printer.bold("category:"),
            listed.powerup.category(),
            printer.bold("source:"),
            listed.scope.label()
        );
        if listed.scope == powerup_core::Scope::Local {
            outln!(
                "    {} run it from this catalog root, or install it with `powerup install {}`",
                printer.bold("hint:"),
                listed.path().display()
            );
        }
    }
    for problem in &discovery.problems {
        errln!(
            "{} {}: {}",
            printer.yellow("warning:"),
            problem.path.display(),
            problem.error
        );
    }
    Ok(0)
}
