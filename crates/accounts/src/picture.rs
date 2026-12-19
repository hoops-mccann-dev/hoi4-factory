//! The profile picture: one small still image per account, checked by reading the file itself.
//!
//! The client crops and scales the picture (256 px is plenty). The server never decodes the
//! image: it reads only the header to learn the real type and size, so the declared type is
//! never trusted. SVG, animated images and anything that is not a still PNG, JPEG or WebP are
//! refused. The bytes are tenant data under row-level security (migration 0104).

use axum::http::StatusCode;
use base64::Engine;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::Row;

use crate::error::{ApiError, RetryClass};
use crate::ids::AccountId;
use crate::ratelimit;
use crate::service::AccountsState;

/// The largest picture the server keeps. Kept in step with the CHECK constraint of 0104.
pub const MAX_PICTURE_BYTES: usize = 64 * 1024;
/// The largest width or height, in pixels.
pub const MAX_PICTURE_SIDE: u32 = 1024;

/// A stored picture.
pub struct Picture {
    pub content_type: String,
    pub bytes: Vec<u8>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

fn refused(message: &str) -> ApiError {
    ApiError::new(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "unsupported_picture",
        message,
        RetryClass::Terminal,
    )
    .with_id("field", "picture")
}

fn too_large() -> ApiError {
    ApiError::new(
        StatusCode::PAYLOAD_TOO_LARGE,
        "payload_too_large",
        format!(
            "A picture may be at most {} KiB. Choose a smaller one or crop it.",
            MAX_PICTURE_BYTES / 1024
        ),
        RetryClass::Terminal,
    )
    .with_id("field", "picture")
}

fn be16(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(*b.get(at)?) << 8 | u32::from(*b.get(at + 1)?))
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(be16(b, at)? << 16 | be16(b, at + 2)?)
}

fn le24(b: &[u8], at: usize) -> Option<u32> {
    Some(
        u32::from(*b.get(at)?) | u32::from(*b.get(at + 1)?) << 8 | u32::from(*b.get(at + 2)?) << 16,
    )
}

/// A PNG: the IHDR size, refused when an `acTL` chunk (animation) comes before the image data.
fn png(b: &[u8]) -> Result<(u32, u32), ApiError> {
    let bad = || refused("This PNG file is damaged.");
    if b.get(12..16) != Some(b"IHDR") {
        return Err(bad());
    }
    let size = (be32(b, 16).ok_or_else(bad)?, be32(b, 20).ok_or_else(bad)?);
    let mut at = 8usize;
    loop {
        let len = be32(b, at).ok_or_else(bad)? as usize;
        let kind = b.get(at + 4..at + 8).ok_or_else(bad)?;
        if kind == b"acTL" {
            return Err(refused(
                "Animated pictures are not supported. Choose a still image.",
            ));
        }
        if kind == b"IDAT" || kind == b"IEND" {
            return Ok(size);
        }
        at = at.checked_add(12 + len).ok_or_else(bad)?;
    }
}

/// A JPEG: the size from the first start-of-frame marker.
fn jpeg(b: &[u8]) -> Result<(u32, u32), ApiError> {
    let bad = || refused("This JPEG file is damaged.");
    let mut at = 2usize;
    loop {
        if *b.get(at).ok_or_else(bad)? != 0xFF {
            return Err(bad());
        }
        let mut marker = *b.get(at + 1).ok_or_else(bad)?;
        while marker == 0xFF {
            at += 1;
            marker = *b.get(at + 1).ok_or_else(bad)?;
        }
        at += 2;
        match marker {
            0x01 | 0xD0..=0xD7 => continue,
            0xD9 | 0xDA => return Err(bad()),
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                let height = be16(b, at + 3).ok_or_else(bad)?;
                let width = be16(b, at + 5).ok_or_else(bad)?;
                return Ok((width, height));
            }
            _ => {
                let len = be16(b, at).ok_or_else(bad)? as usize;
                if len < 2 {
                    return Err(bad());
                }
                at += len;
            }
        }
    }
}

/// A WebP: lossy, lossless or extended. An extended file with the animation flag is refused.
fn webp(b: &[u8]) -> Result<(u32, u32), ApiError> {
    let bad = || refused("This WebP file is damaged.");
    match b.get(12..16).ok_or_else(bad)? {
        b"VP8 " => {
            if b.get(23..26) != Some(&[0x9D, 0x01, 0x2A]) {
                return Err(bad());
            }
            let w = (u32::from(*b.get(26).ok_or_else(bad)?)
                | u32::from(*b.get(27).ok_or_else(bad)?) << 8)
                & 0x3FFF;
            let h = (u32::from(*b.get(28).ok_or_else(bad)?)
                | u32::from(*b.get(29).ok_or_else(bad)?) << 8)
                & 0x3FFF;
            Ok((w, h))
        }
        b"VP8L" => {
            if b.get(20) != Some(&0x2F) {
                return Err(bad());
            }
            let x = |i: usize| b.get(21 + i).map(|v| u32::from(*v)).ok_or_else(bad);
            let w = 1 + (x(0)? | (x(1)? & 0x3F) << 8);
            let h = 1 + (x(1)? >> 6 | x(2)? << 2 | (x(3)? & 0x0F) << 10);
            Ok((w, h))
        }
        b"VP8X" => {
            let flags = *b.get(20).ok_or_else(bad)?;
            if flags & 0x02 != 0 {
                return Err(refused(
                    "Animated pictures are not supported. Choose a still image.",
                ));
            }
            Ok((
                1 + le24(b, 24).ok_or_else(bad)?,
                1 + le24(b, 27).ok_or_else(bad)?,
            ))
        }
        _ => Err(bad()),
    }
}

/// The real content type of `bytes`, from the file itself. Refuses everything else.
pub fn check_picture(bytes: &[u8]) -> Result<&'static str, ApiError> {
    if bytes.is_empty() {
        return Err(refused("Send the picture file as the request body."));
    }
    if bytes.len() > MAX_PICTURE_BYTES {
        return Err(too_large());
    }
    let (kind, (w, h)) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        ("image/png", png(bytes)?)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        ("image/jpeg", jpeg(bytes)?)
    } else if bytes.len() >= 16 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        ("image/webp", webp(bytes)?)
    } else {
        return Err(refused("Only PNG, JPEG and WebP pictures are supported."));
    };
    if w == 0 || h == 0 || w > MAX_PICTURE_SIDE || h > MAX_PICTURE_SIDE {
        return Err(refused(&format!(
            "A picture may be at most {MAX_PICTURE_SIDE} x {MAX_PICTURE_SIDE} pixels."
        )));
    }
    Ok(kind)
}

impl AccountsState {
    /// Stores the picture and returns its new version, which also lands on the account.
    pub async fn put_picture(&self, account: AccountId, bytes: Vec<u8>) -> Result<i64, ApiError> {
        self.limit(ratelimit::PICTURE_ACCOUNT, &account.to_string())?;
        let content_type = check_picture(&bytes)?;
        let now = self.now();
        let mut tx = self.scoped(account).begin().await?;
        // Strictly increasing per account, also across a delete, so a cached old picture is
        // never served under a new version.
        let version: i64 = sqlx::query_scalar(
            "UPDATE accounts SET picture_version =
                 GREATEST((extract(epoch FROM $2::timestamptz) * 1000)::bigint,
                          COALESCE(picture_version, 0) + 1)
             WHERE id = $1 RETURNING picture_version",
        )
        .bind(account.0)
        .bind(now)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO account_pictures (account_id, content_type, bytes, version, updated_at)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (account_id) DO UPDATE SET content_type = EXCLUDED.content_type,
                 bytes = EXCLUDED.bytes, version = EXCLUDED.version, updated_at = EXCLUDED.updated_at",
        )
        .bind(account.0)
        .bind(content_type)
        .bind(&bytes)
        .bind(version)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(version)
    }

    pub async fn get_picture(&self, account: AccountId) -> Result<Option<Picture>, ApiError> {
        let mut tx = self.scoped(account).begin().await?;
        let row = sqlx::query(
            "SELECT content_type, bytes, version, updated_at FROM account_pictures
             WHERE account_id = $1",
        )
        .bind(account.0)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        row.map(|r| {
            Ok(Picture {
                content_type: r.try_get("content_type")?,
                bytes: r.try_get("bytes")?,
                version: r.try_get("version")?,
                updated_at: r.try_get("updated_at")?,
            })
        })
        .transpose()
        .map_err(|e: sqlx::Error| e.into())
    }

    pub async fn delete_picture(&self, account: AccountId) -> Result<(), ApiError> {
        let mut tx = self.scoped(account).begin().await?;
        sqlx::query("DELETE FROM account_pictures WHERE account_id = $1")
            .bind(account.0)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE accounts SET picture_version = NULL WHERE id = $1")
            .bind(account.0)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The picture as it appears in the account export.
    pub(crate) async fn picture_export(&self, account: AccountId) -> Result<Value, ApiError> {
        Ok(match self.get_picture(account).await? {
            None => Value::Null,
            Some(p) => json!({
                "content_type": p.content_type,
                "version": p.version,
                "updated_at": p.updated_at,
                "data_base64": base64::engine::general_purpose::STANDARD.encode(&p.bytes),
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(w: u32, h: u32, animated: bool) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
        b.extend_from_slice(&13u32.to_be_bytes());
        b.extend_from_slice(b"IHDR");
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&h.to_be_bytes());
        b.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
        if animated {
            b.extend_from_slice(&8u32.to_be_bytes());
            b.extend_from_slice(b"acTL");
            b.extend_from_slice(&[0; 12]);
        }
        b.extend_from_slice(&0u32.to_be_bytes());
        b.extend_from_slice(b"IDAT");
        b.extend_from_slice(&[0; 4]);
        b
    }

    fn jpeg_of(w: u16, h: u16) -> Vec<u8> {
        let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
        b.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        b.extend_from_slice(&h.to_be_bytes());
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&[0; 12]);
        b
    }

    fn webp_x(w: u32, h: u32, flags: u8) -> Vec<u8> {
        let mut b = b"RIFF\0\0\0\0WEBPVP8X".to_vec();
        b.extend_from_slice(&10u32.to_le_bytes());
        b.push(flags);
        b.extend_from_slice(&[0, 0, 0]);
        b.extend_from_slice(&(w - 1).to_le_bytes()[..3]);
        b.extend_from_slice(&(h - 1).to_le_bytes()[..3]);
        b
    }

    fn webp_lossless(w: u32, h: u32) -> Vec<u8> {
        let mut b = b"RIFF\0\0\0\0WEBPVP8L".to_vec();
        b.extend_from_slice(&5u32.to_le_bytes());
        b.push(0x2F);
        let bits = (w - 1) | (h - 1) << 14;
        b.extend_from_slice(&bits.to_le_bytes());
        b
    }

    #[test]
    fn still_pictures_of_the_three_types_pass() {
        assert_eq!(
            check_picture(&png_of(256, 256, false)).unwrap(),
            "image/png"
        );
        assert_eq!(check_picture(&jpeg_of(256, 200)).unwrap(), "image/jpeg");
        assert_eq!(check_picture(&webp_x(256, 256, 0)).unwrap(), "image/webp");
        assert_eq!(
            check_picture(&webp_lossless(256, 128)).unwrap(),
            "image/webp"
        );
    }

    #[test]
    fn the_type_comes_from_the_file_and_everything_else_is_refused() {
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
        let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;";
        for bad in [
            &svg[..],
            &gif[..],
            b"",
            b"\x89PNG\r\n\x1a\n",
            b"\xFF\xD8\xFF",
            b"RIFF\0\0\0\0WEBPXXXX",
        ] {
            let err = check_picture(bad).unwrap_err();
            assert_eq!(err.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        }
    }

    #[test]
    fn animated_and_oversized_pictures_are_refused() {
        assert!(check_picture(&png_of(256, 256, true)).is_err());
        assert!(check_picture(&webp_x(256, 256, 0x02)).is_err());
        assert!(check_picture(&png_of(1025, 10, false)).is_err());
        assert!(check_picture(&png_of(0, 10, false)).is_err());
        assert!(check_picture(&jpeg_of(10, 2000)).is_err());
        assert!(check_picture(&webp_lossless(1024, 1024)).is_ok());
        let mut big = png_of(256, 256, false);
        big.resize(MAX_PICTURE_BYTES + 1, 0);
        assert_eq!(
            check_picture(&big).unwrap_err().status,
            StatusCode::PAYLOAD_TOO_LARGE
        );
    }
}
