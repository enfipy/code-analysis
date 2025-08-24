use serde::Serialize;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Serialize)]
pub struct ReportRow {
    pub file: String,
    pub abc: f64,
    pub blank: f64,
    pub cc: f64,
    pub cloc: f64,
    pub cognitive: f64,
    pub halstead: f64,
    pub lloc: f64,
    pub mi: f64,
    pub nargs: f64,
    pub nexits: f64,
    pub nom: f64,
    pub npa: f64,
    pub npm: f64,
    pub ploc: f64,
    pub sloc: f64,
    pub wmc: f64,
}
