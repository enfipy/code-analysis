use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use walkdir::WalkDir;

use rust_code_analysis::{
    CppParser, JavaParser, JavascriptParser, KotlinParser, MozjsParser, PythonParser, RustParser,
    TsxParser, TypescriptParser,
};
use rust_code_analysis::{LANG, ParserTrait, guess_language, metrics, read_file_with_eol};

use crate::formats::Format;

/// How to handle generated metrics
pub enum GenerateMode<'a> {
    /// Write one JSON file per input file under `output_dir`
    ToFiles { output_dir: &'a Path, pretty: bool },
    /// Return metrics as a vector of serde_json::Value in the same JSON shape as rust_code_analysis structures
    Return,
}

/// Generate metrics for all supported files under `input`.
/// - In `ToFiles` mode, writes JSON next to the mirrored path inside `output_dir`.
/// - In `Return` mode, returns a Vec of serde_json::Value (one entry per analyzed file).
pub fn generate_metrics(input: &Path, mode: GenerateMode) -> io::Result<Option<Vec<Value>>> {
    let mut results: Vec<Value> = Vec::new();

    for entry in WalkDir::new(input).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.into_path();
        let Some(source) = read_file_with_eol(&path)? else {
            continue;
        };
        let Some(language) = guess_language(&source, &path).0 else {
            continue;
        };

        let Some(value) = compute_metrics_value(language, source, &path) else {
            continue;
        };

        match &mode {
            GenerateMode::ToFiles { output_dir, pretty } => {
                Format::Json.dump_formats(
                    value,
                    relative_to(input, &path),
                    Some(&output_dir.to_path_buf()),
                    *pretty,
                );
            }
            GenerateMode::Return => {
                results.push(value);
            }
        }
    }

    Ok(match mode {
        GenerateMode::Return => Some(results),
        _ => None,
    })
}

/// Convenience wrapper used by CLI `Gen` command: always write to files
pub fn run_generate(input: &Path, output: &Path, pretty: bool) {
    let _ = generate_metrics(
        input,
        GenerateMode::ToFiles {
            output_dir: output,
            pretty,
        },
    );
}

fn relative_to(root: &Path, full: &Path) -> PathBuf {
    full.strip_prefix(root).unwrap_or(full).to_path_buf()
}

fn compute_metrics_value(language: LANG, source: Vec<u8>, path: &Path) -> Option<Value> {
    fn run_with<T: ParserTrait>(source: Vec<u8>, path: &Path) -> Option<Value> {
        let parser = T::new(source, path, None);
        let space = metrics(&parser, path)?;
        serde_json::to_value(space).ok()
    }
    match language {
        LANG::Rust => run_with::<RustParser>(source, path),
        LANG::Cpp => run_with::<CppParser>(source, path),
        LANG::Java => run_with::<JavaParser>(source, path),
        LANG::Kotlin => run_with::<KotlinParser>(source, path),
        LANG::Python => run_with::<PythonParser>(source, path),
        LANG::Javascript => run_with::<JavascriptParser>(source, path),
        LANG::Mozjs => run_with::<MozjsParser>(source, path),
        LANG::Typescript => run_with::<TypescriptParser>(source, path),
        LANG::Tsx => run_with::<TsxParser>(source, path),
        // Skip comment/preproc pseudo-languages and anything else unsupported for metrics
        _ => None,
    }
}
