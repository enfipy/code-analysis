use crate::types::ReportRow;
use serde_json::Value as JsonValue;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

pub fn is_dir_to_skip(entry: &DirEntry) -> bool {
    if !entry.file_type().is_dir() {
        return false;
    }
    matches!(entry.file_name().to_str(), Some("target") | Some("gen"))
}

pub fn collect_json_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in WalkDir::new(root).follow_links(false).into_iter() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("json") {
            out.push(p.to_path_buf());
        }
    }
    out
}

pub async fn read_json(path: &Path) -> crate::types::Result<JsonValue> {
    let raw = tokio::fs::read_to_string(path).await?;
    let v: JsonValue = serde_json::from_str(&raw)?;
    Ok(v)
}

pub fn pick_number(m: &JsonValue, path: &[&str], fallback: f64) -> f64 {
    let mut cur = m;
    for key in path {
        match cur.get(*key) {
            Some(v) => cur = v,
            None => return fallback,
        }
    }
    match cur {
        JsonValue::Number(n) => n.as_f64().unwrap_or(fallback),
        JsonValue::String(s) => s.parse::<f64>().unwrap_or(fallback),
        _ => fallback,
    }
}

pub fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

pub fn path_without_prefix_up_to_src(p: &str) -> String {
    // Mimic: filePath.replace(/^.*?(?:^|[/\\])src[/\\]/, "") in TS
    if let Some(idx) = p.find("/src/") {
        return p[idx + 1..].to_string(); // keep starting from "src/..."
    }
    if let Some(idx) = p.find("\\src\\") {
        let start = idx + 1;
        return p[start..].replace('\\', "/");
    }
    p.replace('\\', "/")
}

pub async fn summarize(out_dir: &Path) -> crate::types::Result<Vec<ReportRow>> {
    let json_files = collect_json_files(out_dir);
    if json_files.is_empty() {
        return Err(format!("No JSON metrics found in {}", out_dir.display()).into());
    }
    let mut rows = Vec::new();
    for f in json_files {
        let unit = read_json(&f).await?;
        rows.push(unit_to_row(&unit));
    }
    Ok(rows)
}

pub fn summarize_values(units: Vec<JsonValue>) -> crate::types::Result<Vec<ReportRow>> {
    if units.is_empty() {
        return Err("No in-memory JSON metrics provided".into());
    }

    let rows = units.into_iter().map(|u| unit_to_row(&u)).collect();
    Ok(rows)
}

fn unit_to_row(unit: &JsonValue) -> ReportRow {
    let metrics = unit.get("metrics").unwrap_or(&JsonValue::Null);

    let abc_magnitude = {
        let direct = pick_number(metrics, &["abc", "magnitude"], 0.0);
        if direct != 0.0 {
            direct
        } else {
            pick_number(metrics, &["abc", "assignments"], 0.0)
                + pick_number(metrics, &["abc", "branches"], 0.0)
                + pick_number(metrics, &["abc", "conditions"], 0.0)
        }
    };

    let mi_vs = pick_number(metrics, &["mi", "mi_visual_studio"], 0.0);
    let halstead_volume = pick_number(metrics, &["halstead", "volume"], 0.0);

    let nom_total = {
        let total = pick_number(metrics, &["nom", "total"], 0.0);
        if total != 0.0 {
            total
        } else {
            pick_number(metrics, &["nom", "functions"], 0.0)
                + pick_number(metrics, &["nom", "closures"], 0.0)
        }
    };

    let name = unit.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let file = path_without_prefix_up_to_src(name);

    ReportRow {
        file,
        abc: abc_magnitude,
        blank: pick_number(metrics, &["loc", "blank"], 0.0),
        cc: pick_number(metrics, &["cyclomatic", "sum"], 0.0),
        cloc: pick_number(metrics, &["loc", "cloc"], 0.0),
        cognitive: pick_number(metrics, &["cognitive", "sum"], 0.0),
        halstead: halstead_volume,
        lloc: pick_number(metrics, &["loc", "lloc"], 0.0),
        mi: round2(mi_vs),
        nargs: {
            let avg = pick_number(metrics, &["nargs", "average"], f64::NAN);
            if avg.is_nan() {
                pick_number(metrics, &["nargs", "total"], 0.0)
            } else {
                avg
            }
        },
        nexits: {
            let sum = pick_number(metrics, &["nexits", "sum"], f64::NAN);
            if sum.is_nan() {
                pick_number(metrics, &["nexits", "average"], 0.0)
            } else {
                sum
            }
        },
        nom: nom_total,
        npa: pick_number(metrics, &["npa", "sum"], 0.0),
        npm: pick_number(metrics, &["npm", "sum"], 0.0),
        ploc: pick_number(metrics, &["loc", "ploc"], 0.0),
        sloc: pick_number(metrics, &["loc", "sloc"], 0.0),
        wmc: {
            let w = pick_number(metrics, &["wmc", "sum"], f64::NAN);
            if w.is_nan() {
                pick_number(metrics, &["cyclomatic", "sum"], 0.0)
            } else {
                w
            }
        },
    }
}
