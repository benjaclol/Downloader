use crate::models::download::DownloadProgress;

#[derive(Debug, Clone, PartialEq)]
pub enum ParsedOutputLine {
    Progress(DownloadProgress),
    PostProcessing,
    FinalPath(String),
    Other,
}

fn parse_optional_f64(raw: &str) -> Option<f64> {
    let trimmed = raw.trim().trim_end_matches('%').trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("NA") || trimmed.eq_ignore_ascii_case("None") {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)
}

fn parse_optional_u64(raw: &str) -> Option<u64> {
    parse_optional_f64(raw).map(|v| v.round() as u64)
}

pub fn parse_yt_dlp_line(line: &str) -> ParsedOutputLine {
    let trimmed = line.trim();

    if let Some(rest) = trimmed.strip_prefix("FINALPATH|") {
        let path = rest.trim();
        if !path.is_empty() {
            return ParsedOutputLine::FinalPath(path.to_string());
        }
        return ParsedOutputLine::Other;
    }

    if trimmed.starts_with("PPPROG|")
        || trimmed.starts_with("[Merger]")
        || trimmed.starts_with("[ExtractAudio]")
        || trimmed.starts_with("[VideoRemuxer]")
    {
        return ParsedOutputLine::PostProcessing;
    }

    if let Some(rest) = trimmed.strip_prefix("DLPROG|") {
        let parts: Vec<&str> = rest.split('|').collect();
        if parts.len() >= 6 {
            let percent = parse_optional_f64(parts[0]).map(|p| p.clamp(0.0, 100.0));
            let downloaded_bytes = parse_optional_u64(parts[1]);
            let total_bytes = parse_optional_u64(parts[2]).or_else(|| parse_optional_u64(parts[3]));
            let speed_bytes_per_sec = parse_optional_f64(parts[4]);
            let eta_seconds = parse_optional_u64(parts[5]);

            return ParsedOutputLine::Progress(DownloadProgress {
                percent,
                speed_bytes_per_sec,
                downloaded_bytes,
                total_bytes,
                eta_seconds,
                phase: "downloading".to_string(),
            });
        }
    }

    ParsedOutputLine::Other
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_progress_template_line() {
        let line = "DLPROG| 45.2%|10485760|23198720|NA|2621440.5|5";
        let parsed = parse_yt_dlp_line(line);
        assert_eq!(
            parsed,
            ParsedOutputLine::Progress(DownloadProgress {
                percent: Some(45.2),
                downloaded_bytes: Some(10_485_760),
                total_bytes: Some(23_198_720),
                speed_bytes_per_sec: Some(2_621_440.5),
                eta_seconds: Some(5),
                phase: "downloading".to_string(),
            })
        );
    }

    #[test]
    fn preserves_unavailable_metrics_as_none_without_inventing_values() {
        let line = "DLPROG|NA|512000|NA|NA|NA|NA";
        let parsed = parse_yt_dlp_line(line);
        assert_eq!(
            parsed,
            ParsedOutputLine::Progress(DownloadProgress {
                percent: None,
                downloaded_bytes: Some(512_000),
                total_bytes: None,
                speed_bytes_per_sec: None,
                eta_seconds: None,
                phase: "downloading".to_string(),
            })
        );
    }

    #[test]
    fn detects_postprocessing_and_final_path() {
        assert_eq!(
            parse_yt_dlp_line("PPPROG|started"),
            ParsedOutputLine::PostProcessing
        );
        assert_eq!(
            parse_yt_dlp_line(r"FINALPATH|C:\Downloads\video.mp4"),
            ParsedOutputLine::FinalPath(r"C:\Downloads\video.mp4".to_string())
        );
    }
}
