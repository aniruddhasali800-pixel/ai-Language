mod ast;
mod codegen;
mod error;
mod parser;
mod semantic;

use clap::{Parser, Subcommand};
use miette::Report;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "one-compiler", version, about = "Compiler for the One language")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse and type-check a .one file and its imports
    Check {
        /// Path to the entry .one file
        file: PathBuf,
    },
    /// Compile a .one file into React/Next.js TSX and Node.js route handlers
    Build {
        /// Path to the entry .one file
        file: PathBuf,
        /// Target Next.js app directory
        #[arg(long, default_value = "demo")]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Check { file } => run_check(&file),
        Command::Build { file, out } => run_build(&file, &out),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{:?}", Report::new(err));
            ExitCode::FAILURE
        }
    }
}

fn run_check(file: &PathBuf) -> Result<(), error::OneError> {
    let checked = semantic::load_and_check(file)?;
    println!(
        "Checked {} module(s) with 0 errors: {}",
        checked.modules.len(),
        file.display()
    );
    Ok(())
}

fn run_build(file: &PathBuf, out: &PathBuf) -> Result<(), error::OneError> {
    let checked = semantic::load_and_check(file)?;
    let generated = codegen::generate_project(&checked, out)?;
    println!(
        "Compiled {} module(s) into {} generated file(s):",
        checked.modules.len(),
        generated.len()
    );
    for item in generated {
        println!("  [{}] {}", item.kind, item.path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_program;

    #[test]
    fn parses_component_and_page_and_api() {
        let comp_src = r##"
component Border(
  color: Color = "#334155",
  size: Length = "1px",
  radius: Length = "8px"
) {
  <Box border="{size} solid {color}" radius="{radius}" padding="16px">
    {children}
  </Box>
}
"##;
        let prog = parse_program("Border.one", comp_src).expect("component should parse");
        assert_eq!(prog.components.len(), 1);
        assert_eq!(prog.components[0].params.len(), 3);

        let page_src = r##"
import Border from "../components/Border"

function greeting(name: Text) -> Text {
  return "Hello, {name}!"
}

page Home {
  load apiGreeting from "/api/greeting"

  <Border color="#2563EB" size="2px" radius="12px">
    <Heading>{greeting("Sam")}</Heading>
    <Text>A simple bordered card.</Text>
    <Button onClick={reload apiGreeting}>Refresh</Button>
  </Border>
}

api GET "/api/greeting" {
  return json { message: greeting("World") }
}
"##;
        let prog = parse_program("Home.one", page_src).expect("page should parse");
        assert_eq!(prog.imports.len(), 1);
        assert_eq!(prog.functions.len(), 1);
        assert_eq!(prog.pages.len(), 1);
        assert_eq!(prog.apis.len(), 1);
    }

    #[test]
    fn reports_mismatched_closing_tag() {
        let bad = r#"
page Home {
  <Box>
    <Text>Oops</Heading>
  </Box>
}
"#;
        let err = parse_program("bad.one", bad).expect_err("should fail on mismatched tag");
        assert!(matches!(err, error::OneError::MismatchedClosingTag { .. }));
    }

    #[test]
    fn semantic_check_and_codegen_on_sample_project() {
        let tmp = std::env::temp_dir().join("one_compiler_test_proj");
        let _ = std::fs::remove_dir_all(&tmp);
        let comp_dir = tmp.join("components");
        let page_dir = tmp.join("pages");
        let out_dir = tmp.join("out");
        std::fs::create_dir_all(&comp_dir).unwrap();
        std::fs::create_dir_all(&page_dir).unwrap();

        std::fs::write(
            comp_dir.join("Border.one"),
            r##"
component Border(
  color: Color = "#334155",
  size: Length = "1px",
  radius: Length = "8px"
) {
  <Box border="{size} solid {color}" radius="{radius}" padding="16px">
    {children}
  </Box>
}
"##,
        )
        .unwrap();

        let home_path = page_dir.join("Home.one");
        std::fs::write(
            &home_path,
            r##"
import Border from "../components/Border"

function greeting(name: Text) -> Text {
  return "Hello, {name}!"
}

page Home {
  load apiGreeting from "/api/greeting"

  <Border color="#2563EB" size="2px" radius="12px">
    <Heading>{greeting("Sam")}</Heading>
    <Text>A simple bordered card.</Text>
    <Button onClick={reload apiGreeting}>Refresh</Button>
  </Border>
}

api GET "/api/greeting" {
  return json { message: greeting("World") }
}
"##,
        )
        .unwrap();

        let checked = semantic::load_and_check(&home_path).expect("sample should type-check");
        assert_eq!(checked.modules.len(), 2);

        let files = codegen::generate_project(&checked, &out_dir).expect("codegen should succeed");
        assert_eq!(files.len(), 3);
        assert!(out_dir.join("components/one/Border.tsx").exists());
        assert!(out_dir.join("app/page.tsx").exists());
        assert!(out_dir.join("app/api/greeting/route.ts").exists());

        let route_ts = std::fs::read_to_string(out_dir.join("app/api/greeting/route.ts")).unwrap();
        assert!(route_ts.contains("NextResponse.json"));
        assert!(route_ts.contains("export async function GET()"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn semantic_rejects_invalid_component_prop() {
        let tmp = std::env::temp_dir().join("one_compiler_test_bad_prop");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let bad_file = tmp.join("Bad.one");
        std::fs::write(
            &bad_file,
            r##"
component Border(color: Color = "#334155") {
  <Box border="1px solid {color}">{children}</Box>
}

page Home {
  <Border unknownProp="oops">
    <Text>Hi</Text>
  </Border>
}
"##,
        )
        .unwrap();

        let err = semantic::load_and_check(&bad_file).expect_err("should reject unknownProp");
        assert!(matches!(err, error::OneError::InvalidProperty { .. }));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn semantic_check_and_codegen_on_si_page() {
        let tmp = std::env::temp_dir().join("one_compiler_test_si_page");
        let _ = std::fs::remove_dir_all(&tmp);
        let out_dir = tmp.join("out");
        std::fs::create_dir_all(&tmp).unwrap();

        let si_path = tmp.join("hello.si");
        std::fs::write(
            &si_path,
            r##"
<Page title="A simpler way to build for the web">
  <Border color="#786cff" size="2px" radius="22px" padding="28px">
    <Heading>Hello from One</Heading>
    <Text>This page is written in .si.</Text>
    <Button>Run my first .si page</Button>
  </Border>
</Page>
"##,
        )
        .unwrap();

        let checked = semantic::load_and_check(&si_path).expect(".si page should check");
        let files = codegen::generate_project(&checked, &out_dir).expect("codegen should succeed");
        assert_eq!(files.len(), 2);
        let page_tsx = std::fs::read_to_string(out_dir.join("app/page.tsx")).unwrap();
        assert!(page_tsx.contains("A simpler way to build for the web"));
        assert!(page_tsx.contains("/one-logo.png"));
        assert!(page_tsx.contains("Hello from One"));
        assert!(out_dir.join("components/one/Border.tsx").exists());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn semantic_check_and_codegen_on_si_page_with_si_module_import() {
        let tmp = std::env::temp_dir().join("one_compiler_test_si_module");
        let _ = std::fs::remove_dir_all(&tmp);
        let mod_dir = tmp.join("modules").join("greeting");
        let ex_dir = tmp.join("examples");
        let out_dir = tmp.join("out");
        std::fs::create_dir_all(&mod_dir).unwrap();
        std::fs::create_dir_all(&ex_dir).unwrap();

        std::fs::write(
            mod_dir.join("Greeting.si"),
            r##"
component Greeting(name: Text = "World") {
  <Box padding="12px" radius="8px">
    <Text>Module greeting: Hello, {name}!</Text>
  </Box>
}
"##,
        )
        .unwrap();

        let si_path = ex_dir.join("hello.si");
        std::fs::write(
            &si_path,
            r##"
import Greeting from "../modules/greeting/Greeting"

<Page title="A simpler way to build for the web">
  <Border color="#786cff" size="2px" radius="22px" padding="28px">
    <Heading>Hello from One</Heading>
    <Greeting name="Sam" />
  </Border>
</Page>
"##,
        )
        .unwrap();

        let checked = semantic::load_and_check(&si_path).expect(".si module import should check");
        assert_eq!(checked.modules.len(), 2);
        let files = codegen::generate_project(&checked, &out_dir).expect("codegen should succeed");
        assert_eq!(files.len(), 3);
        assert!(out_dir.join("components/one/Greeting.tsx").exists());
        assert!(out_dir.join("components/one/Border.tsx").exists());
        assert!(out_dir.join("app/page.tsx").exists());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
