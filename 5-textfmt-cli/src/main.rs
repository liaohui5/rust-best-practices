use clap::Parser;
use textfmt_cli::{Cli, SubCmds};

#[derive(Debug)]
struct Output {
    before: String,
    after: String,
    is_contains: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if cli.debug {
        println!("{cli:?}");
    }

    let result: Result<Output, Box<dyn std::error::Error>> = match cli.subcmds {
        Some(SubCmds::Upper { text }) => Ok(Output {
            before: text.clone(),
            after: text.to_uppercase(),
            is_contains: false,
        }),
        Some(SubCmds::Lower { text }) => Ok(Output {
            before: text.clone(),
            after: text.to_lowercase(),
            is_contains: false,
        }),
        Some(SubCmds::Contains {
            keyword,
            ignore_case,
            text,
        }) => {
            let is_contains = if ignore_case {
                text.to_lowercase().contains(&keyword.to_lowercase())
            } else {
                text.contains(&keyword)
            };
            Ok(Output {
                before: text,
                after: String::new(),
                is_contains,
            })
        }
        None => Err("Subcommand not found!".into()),
    };

    let output = result?;

    if let Some(f) = cli.format
        && f == "json"
    {
        let output_text =
            r#"{"before":"{{before}}","after":"{{after}}","is_contains":{{is_contains}}}"#
                .replace("{{before}}", &output.before)
                .replace("{{after}}", &output.after)
                .replace("{{is_contains}}", &output.is_contains.to_string());
        println!("{output_text}")
    } else {
        println!("{output:?}");
    }

    Ok(())
}
