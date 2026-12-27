use std::io::{self, BufRead};

#[derive(Debug, PartialEq, Eq)]
pub struct CompressReport {
    pub output: String,
    pub original_lines: usize,
    pub compressed_lines: usize,
    pub estimated_tokens_saved: usize,
}

fn is_critical_line(line: &str) -> bool {
    line.contains("ERROR")
        || line.contains("PANIC")
        || line.contains("FATAL")
        || line.contains("Exception")
}

fn flush_run(out: &mut String, compressed_lines: &mut usize, line: Option<&str>, count: usize) {
    let Some(text) = line else {
        return;
    };
    if !out.is_empty() {
        out.push('\n');
    }
    if count > 1 {
        out.push_str(text);
        out.push_str(&format!(" (x{count})"));
    } else {
        out.push_str(text);
    }
    *compressed_lines += 1;
}

pub fn compress_reader<R: BufRead>(reader: R) -> io::Result<CompressReport> {
    let mut out = String::new();
    let mut original_lines = 0usize;
    let mut compressed_lines = 0usize;
    let mut raw_bytes = 0usize;

    let mut pending_line: Option<String> = None;
    let mut pending_count = 0usize;

    let mut lines = reader.lines();

    for line_res in lines {
        let mut line = line_res?;
        raw_bytes += line.len() + 1;
        original_lines += 1;

        if line.ends_with('\r') {
            line.pop();
        }

        if is_critical_line(&line) {
            flush_run(
                &mut out,
                &mut compressed_lines,
                pending_line.as_deref(),
                pending_count,
            );
            pending_line = None;
            pending_count = 0;

            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&line);
            compressed_lines += 1;
            continue;
        }

        match pending_line.as_deref() {
            Some(prev) if prev == line => {
                pending_count += 1;
            }
            _ => {
                flush_run(
                    &mut out,
                    &mut compressed_lines,
                    pending_line.as_deref(),
                    pending_count,
                );
                pending_line = Some(line);
                pending_count = 1;
            }
        }
    }

    flush_run(
        &mut out,
        &mut compressed_lines,
        pending_line.as_deref(),
        pending_count,
    );

    let saved_bytes = raw_bytes.saturating_sub(out.len());
    let estimated_tokens_saved = saved_bytes / 4;

    Ok(CompressReport {
        output: out,
        original_lines,
        compressed_lines,
        estimated_tokens_saved,
    })
}

pub fn compress_logs(input: &str) -> CompressReport {
    let cursor = io::Cursor::new(input.as_bytes());
    compress_reader(cursor).expect("lectura en memoria no debería fallar")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn collapses_duplicates_and_keeps_error() {
        let input = "INFO ok\nINFO ok\nINFO ok\nERROR boom at line 42\n";
        let report = compress_logs(input);
        assert!(report.output.contains("INFO ok (x3)"));
        assert!(report.output.contains("ERROR boom at line 42"));
        assert!(report.compressed_lines < report.original_lines);
    }

    #[test]
    fn streaming_matches_critical_ordering() {
        let data = b"INFO tick\nINFO tick\nPANIC disk full\nINFO tick\nINFO tick\n";
        let reader = BufReader::new(&data[..]);
        let report = compress_reader(reader).unwrap();

        assert_eq!(report.original_lines, 5);
        assert_eq!(report.compressed_lines, 3);
        assert_eq!(
            report.output,
            "INFO tick (x2)\nPANIC disk full\nINFO tick (x2)"
        );
    }
}
