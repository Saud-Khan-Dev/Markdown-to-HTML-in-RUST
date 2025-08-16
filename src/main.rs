use std::{fs, path::PathBuf};

use clap::Parser;
use maud::{DOCTYPE, Markup, PreEscaped, html};
use pulldown_cmark::{Options, Parser as MarkdownParser, html};

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, short)]
    input: PathBuf,

    #[arg(long, short)]
    output: Option<PathBuf>,
}

fn render_html_page(content: &str) -> Markup {
    html! {
        (DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                title { "Markdown to HTML Page" }
            }
            body {
                (PreEscaped(content.to_string()))
            }
        }
    }
}

fn main() {
    let args = Args::parse();
    let mut markdown_input = fs::read_to_string(args.input).expect("Unable to read from Markdown");
    let extension = "html";
     markdown_input.push_str(extension);
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = MarkdownParser::new_ext(&markdown_input, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    let full_html_output = render_html_page(&html_output).into_string();
    match &args.output {
        Some(path)=>fs::write(path, full_html_output).expect("Failed to write"),
        None=> println!("Path not provided")
    }
}
