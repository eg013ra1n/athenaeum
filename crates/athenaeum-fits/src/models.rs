//! The catalog's frame row and its two enums: what a FITS/XISF header reads into. `athenaeum-core::models` re-exports
//! them.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum FileFormat {
    FITS,
    XISF,
}

/// Represents a FITS/XISF frame with metadata
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Frame {
    pub id: Option<i64>,
    pub file_id: i64,
    pub object: Option<String>,
    pub date_obs: Option<DateTime<Utc>>,
    pub telescop: Option<String>,
    pub instrume: Option<String>,
    pub exptime: Option<f64>,
    pub filter: Option<String>,
    pub imagetyp: Option<ImageType>,
    pub is_master: bool,
    pub gain: Option<f64>,
    pub offset: Option<f64>,
    pub binning: Option<String>,
    pub xbinning: Option<i32>,
    pub ybinning: Option<i32>,
    pub ccd_temp: Option<f64>,
    pub set_temp: Option<f64>,
    pub focallen: Option<f64>,
    pub xpixsz: Option<f64>,
    pub ypixsz: Option<f64>,
    pub naxis1: Option<i32>,
    pub naxis2: Option<i32>,
    pub ra: Option<f64>,
    pub dec: Option<f64>,
    pub sitelat: Option<f64>,
    pub lat_obs: Option<f64>,
    pub sitelong: Option<f64>,
    pub long_obs: Option<f64>,
    pub objctra: Option<String>,
    pub objctdec: Option<String>,
    pub override_: bool,
    pub swcreate: Option<String>,
    /// Bayer pattern for OSC cameras (e.g., "RGGB", "BGGR")
    /// None indicates a mono camera
    pub bayerpat: Option<String>,
    /// CFA phase offset along X (XBAYROFF), as declared by the source header.
    /// `None` means the source did not declare one — never substitute 0: a
    /// fabricated phase silently swaps the color channels of every consumer
    /// that debayers the frame.
    ///
    /// NOTE: index-based readers currently leave this None regardless of
    /// the stored value — consumers needing the real value must query
    /// frames.xbayroff/ybayroff/roworder directly.
    pub xbayroff: Option<i64>,
    /// CFA phase offset along Y (YBAYROFF). Same "absent stays None" rule as
    /// `xbayroff`.
    ///
    /// NOTE: index-based readers currently leave this None regardless of
    /// the stored value — consumers needing the real value must query
    /// frames.xbayroff/ybayroff/roworder directly.
    pub ybayroff: Option<i64>,
    /// Row order as declared by the source header (`ROWORDER`, e.g.
    /// "TOP-DOWN" / "BOTTOM-UP"), stored verbatim. `None` means the header is
    /// silent — the astronomical bottom-up default is a *rendering* decision
    /// (see `orientation.rs`), not something to write back into the catalog.
    ///
    /// NOTE: index-based readers currently leave this None regardless of
    /// the stored value — consumers needing the real value must query
    /// frames.xbayroff/ybayroff/roworder directly.
    pub roworder: Option<String>,
    /// Image position angle in degrees (North through East)
    /// Extracted from CROTA2 or computed from CD matrix
    pub rotation: Option<f64>,
    pub uuid: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum ImageType {
    Light,
    Dark,
    Flat,
    Bias,
    DarkFlat,
    MasterLight,
    MasterDark,
    MasterFlat,
    MasterBias,
    MasterDarkFlat,
}

impl ImageType {
    pub fn from_str(s: &str) -> Option<Self> {
        let s_upper = s.to_uppercase();
        match s_upper.as_str() {
            // Light frames: IRAF, SBFITSEXT, INDI FRAME keyword
            "LIGHT" | "LIGHT FRAME" => Some(Self::Light),
            // Dark frames: IRAF, SBFITSEXT
            "DARK" | "DARK FRAME" => Some(Self::Dark),
            // Flat frames: IRAF, SBFITSEXT ("Flat Field"), INDI ("Flat Frame"), observatory variants
            "FLAT" | "FLAT FIELD" | "FLAT FRAME" | "FLATFIELD"
                | "SKY FLAT" | "DOME FLAT" | "TWILIGHT FLAT" => Some(Self::Flat),
            // Bias frames: IRAF, SBFITSEXT, "Offset" alias
            "BIAS" | "BIAS FRAME" | "OFFSET" | "OFFSET FRAME" => Some(Self::Bias),
            // Dark flats: various software
            "DARKFLAT" | "DARK FLAT" | "DARK FLAT FRAME"
                | "FLATDARK" | "FLAT DARK" | "FLAT DARK FRAME" => Some(Self::DarkFlat),
            // Master frames
            "MASTER LIGHT" | "MASTERLIGHT" | "MASTER LIGHT FRAME" => Some(Self::MasterLight),
            "MASTER DARK" | "MASTERDARK" | "MASTER DARK FRAME" => Some(Self::MasterDark),
            "MASTER FLAT" | "MASTERFLAT" | "MASTER FLAT FIELD" | "MASTER FLAT FRAME" => Some(Self::MasterFlat),
            "MASTER BIAS" | "MASTERBIAS" | "MASTER BIAS FRAME"
                | "MASTER OFFSET" | "MASTEROFFSET" => Some(Self::MasterBias),
            "MASTER DARK FLAT" | "MASTERDARKFLAT" | "MASTER DARKFLAT"
                | "MASTER FLAT DARK" | "MASTERFLATDARK" | "MASTER FLATDARK" => Some(Self::MasterDarkFlat),
            _ => None,
        }
    }

    pub fn is_master(&self) -> bool {
        matches!(
            self,
            Self::MasterLight | Self::MasterDark | Self::MasterFlat | Self::MasterBias | Self::MasterDarkFlat
        )
    }
}
