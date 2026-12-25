use anyhow::Result;
use trick_core::model::value_to_string;
use trick_core::{InputSpec, LoadedTrick, Store};

use crate::style::Printer;

pub fn run(store: &Store, name: &str, printer: Printer) -> Result<u8> {
    let trick = store.resolve(name)?;

    outln!(
        "{} {}",
        printer.sparkle(),
        printer.accent_bold(trick.name())
    );
    outln!();

    field(printer, "Version", trick.version());
    field(printer, "Description", trick.description());
    field(printer, "Source", source_label(store, &trick));
    field(printer, "Manifest", trick.manifest_path().display());
    field(
        printer,
        "Author",
        if trick.manifest().author.is_empty() {
            "-".to_owned()
        } else {
            trick.manifest().author.clone()
        },
    );
    field(
        printer,
        "Tags",
        if trick.tags().is_empty() {
            "-".to_owned()
        } else {
            trick.tags().join(", ")
        },
    );

    print_inputs(trick.inputs(), printer);
    field(printer, "Command", &trick.manifest().run.command);
    outln!();

    outln!(
        "{}  {}",
        printer.accent_bold("TRICK.md"),
        printer.dim(trick.doc_path().display())
    );
    if trick.doc().trim().is_empty() {
        outln!("{}", printer.dim("(the documentation file is empty)"));
    } else {
        out!("{}", trick.doc());
        if !trick.doc().ends_with('\n') {
            outln!();
        }
    }

    Ok(0)
}

fn field(printer: Printer, label: &str, value: impl std::fmt::Display) {
    let padding = 12usize.saturating_sub(label.chars().count());
    outln!("  {}{} {}", printer.bold(label), " ".repeat(padding), value);
}

fn print_inputs(inputs: &[InputSpec], printer: Printer) {
    if inputs.is_empty() {
        field(printer, "Inputs", "none");
        return;
    }

    outln!("  {}", printer.bold("Inputs"));
    let width = inputs
        .iter()
        .map(|input| input.name.chars().count())
        .max()
        .unwrap_or(4);

    for input in inputs {
        let required = if input.required {
            "required"
        } else {
            "optional"
        };
        let mut line = format!(
            "    {:<width$}  {:<7}  {:<8}",
            input.name,
            input.kind.as_str(),
            required
        );

        if let Ok(Some(default)) = input.default_string() {
            line.push_str(&format!("  default: {default}"));
        }
        if !input.choices.is_empty() {
            let choices = input
                .choices
                .iter()
                .map(|value| value_to_string(input.kind, value).unwrap_or_else(|_| "?".to_owned()))
                .collect::<Vec<_>>()
                .join(", ");
            line.push_str(&format!("  choices: {choices}"));
        }
        if !input.description.is_empty() {
            line.push_str(&format!("  {}", input.description));
        }

        outln!("{line}");
    }
}

fn source_label(store: &Store, trick: &LoadedTrick) -> String {
    let local = store.paths().local_tricks_dir().join(trick.name());
    let user = store.paths().user_tricks_dir().join(trick.name());
    let scope = if trick.root() == local {
        "local"
    } else if trick.root() == user {
        "installed"
    } else {
        "path"
    };
    format!("{scope} ({})", trick.root().display())
}
