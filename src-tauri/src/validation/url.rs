use url::Url;

use crate::models::error::AppError;
use crate::models::media::UrlValidationResult;

const MAX_URL_LENGTH: usize = 2048;

pub fn validate_and_normalize_url(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();

    if trimmed.is_empty() {
        return Err(AppError::InvalidUrl(
            "Introduce un enlace antes de analizar.".to_string(),
        ));
    }

    if trimmed.len() > MAX_URL_LENGTH {
        return Err(AppError::InvalidUrl(
            "El enlace excede la longitud máxima permitida.".to_string(),
        ));
    }

    if trimmed.starts_with('-') {
        return Err(AppError::InvalidUrl(
            "El enlace no puede comenzar con un guion.".to_string(),
        ));
    }

    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(AppError::InvalidUrl(
            "El enlace contiene espacios o caracteres de control no válidos.".to_string(),
        ));
    }

    let parsed = Url::parse(trimmed).map_err(|_| {
        AppError::InvalidUrl(
            "El formato del enlace no es válido. Debe comenzar con http:// o https://."
                .to_string(),
        )
    })?;

    match parsed.scheme() {
        "http" | "https" => {}
        scheme => {
            return Err(AppError::InvalidUrl(format!(
                "Protocolo '{scheme}' no compatible. Solo se permiten enlaces http y https."
            )));
        }
    }

    let Some(host) = parsed.host_str() else {
        return Err(AppError::InvalidUrl(
            "El enlace no contiene un dominio válido.".to_string(),
        ));
    };

    if !host.contains('.') && host != "localhost" {
        return Err(AppError::InvalidUrl(
            "El dominio del enlace no parece válido.".to_string(),
        ));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::InvalidUrl(
            "No se permiten credenciales incrustadas en la URL.".to_string(),
        ));
    }

    Ok(parsed.to_string())
}

pub fn check_url(raw: &str) -> UrlValidationResult {
    match validate_and_normalize_url(raw) {
        Ok(normalized) => UrlValidationResult {
            valid: true,
            normalized_url: Some(normalized),
            error: None,
        },
        Err(AppError::InvalidUrl(msg)) => UrlValidationResult {
            valid: false,
            normalized_url: None,
            error: Some(msg),
        },
        Err(err) => UrlValidationResult {
            valid: false,
            normalized_url: None,
            error: Some(err.to_string()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_https_and_http_urls() {
        let res = validate_and_normalize_url("  https://www.youtube.com/watch?v=dQw4w9WgXcQ  ");
        assert_eq!(
            res.unwrap(),
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
        );

        let http = validate_and_normalize_url("http://vimeo.com/123456");
        assert!(http.is_ok());
    }

    #[test]
    fn rejects_empty_and_malformed_urls() {
        assert!(validate_and_normalize_url("").is_err());
        assert!(validate_and_normalize_url("   ").is_err());
        assert!(validate_and_normalize_url("youtube.com/watch?v=123").is_err());
        assert!(validate_and_normalize_url("https://notadomain/video").is_err());
    }

    #[test]
    fn rejects_flag_injection_non_http_and_embedded_credentials() {
        assert!(validate_and_normalize_url("--exec calc.exe").is_err());
        assert!(validate_and_normalize_url("file:///C:/Windows/win.ini").is_err());
        assert!(validate_and_normalize_url("javascript:alert(1)").is_err());
        assert!(validate_and_normalize_url("https://user:pass@example.com/v").is_err());
        assert!(validate_and_normalize_url("https://example.com/video\n--exec").is_err());
    }
}
