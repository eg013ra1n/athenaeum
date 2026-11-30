// Header-pass parity tests that need the catalog's zip store, archive writer and fingerprint: they stay in core,
// the reader they exercise lives in athenaeum-fits.

use super::*;
use crate::header_fallbacks::HeaderFallbackConfig;
use crate::models::Frame;
use std::path::Path;
use crate::archive::models::ArchiveCompression;
use crate::archive::zip_writer::{build_zip, ZipEntry};
use crate::fingerprint::compute_header_fingerprint;
use crate::fits_writer::{write_xisf_f32, Card, CardValue};
use std::path::PathBuf;
use tempfile::TempDir;

fn card(s: &str) -> [u8; 80] {
    let mut out = [b' '; 80];
    out[..s.len()].copy_from_slice(s.as_bytes());
    out
}

/// A FITS file with a real-looking light header, one data block of zeros after it.
/// `extra_blocks` extra header blocks of COMMENT cards push END into a later block.
fn write_light_fits(path: &Path, extra_blocks: usize) -> usize {
    let mut cards: Vec<[u8; 80]> = vec![
        card("SIMPLE  =                    T"),
        card("BITPIX  =                   16"),
        card("NAXIS   =                    2"),
        card("NAXIS1  =                    4"),
        card("NAXIS2  =                    2"),
        card("OBJECT  = 'M33     '"),
        card("TELESCOP= 'RC8     '"),
        card("INSTRUME= 'ASI2600MM'"),
        card("IMAGETYP= 'Light   '"),
        card("FILTER  = 'Ha      '"),
        card("EXPTIME =                300.0"),
        card("GAIN    =                  100"),
        card("OFFSET  =                   50"),
        card("XBINNING=                    1"),
        card("YBINNING=                    1"),
        card("CCD-TEMP=                -10.0"),
        card("DATE-OBS= '2024-01-15T20:30:45.123'"),
        card("RA      =              23.4621"),
        card("DEC     =              30.6599"),
    ];
    for i in 0..extra_blocks * 36 {
        cards.push(card(&format!("COMMENT filler {i}")));
    }
    cards.push(card("END"));
    let mut header: Vec<u8> = cards.iter().flat_map(|c| c.iter().copied()).collect();
    while header.len() % 2880 != 0 {
        header.push(b' ');
    }
    let header_len = header.len();
    let mut file = header;
    file.extend_from_slice(&[0u8; 2880]);
    std::fs::write(path, file).unwrap();
    header_len
}

fn assert_same(a: &(Frame, String), b: &(Frame, String)) {
    assert_eq!(a.1, b.1, "header text differs");
    assert_eq!(compute_header_fingerprint(&a.1), compute_header_fingerprint(&b.1));
    assert_eq!(serde_json::to_value(&a.0).unwrap(), serde_json::to_value(&b.0).unwrap());
}

#[test]
fn fits_bytes_and_disk_parse_give_identical_frame_header_and_fingerprint() {
    let dir = TempDir::new().unwrap();
    for extra_blocks in [0, 2] {
        let p = dir.path().join(format!("L_{extra_blocks}.fits"));
        let header_len = write_light_fits(&p, extra_blocks);
        let disk = parse_fits_with_header(&p, 7, &HeaderFallbackConfig::default()).unwrap();
        let all = std::fs::read(&p).unwrap();
        // Exactly what zip_store::reader::read_headers hands over: the blocks through END.
        let from_bytes = parse_fits_header_bytes(&all[..header_len], 7, &p, &HeaderFallbackConfig::default()).unwrap();
        assert_same(&disk, &from_bytes);
        // Bytes past END (a caller that passes the whole file) change nothing.
        assert_same(&disk, &parse_fits_header_bytes(&all, 7, &p, &HeaderFallbackConfig::default()).unwrap());
        assert_eq!(disk.0.object.as_deref(), Some("M33"));
        assert_eq!(disk.0.filter.as_deref(), Some("Ha"));
    }
}

#[test]
fn fits_bytes_without_end_are_refused() {
    let dir = TempDir::new().unwrap();
    let p = dir.path().join("L.fits");
    write_light_fits(&p, 0);
    let all = std::fs::read(&p).unwrap();
    let err = parse_fits_header_bytes(&all[..80 * 15], 1, &p, &HeaderFallbackConfig::default()).unwrap_err();
    assert!(err.to_string().contains("END"), "{err}");
    assert!(parse_fits_header_bytes(&[], 1, &p, &HeaderFallbackConfig::default()).is_err());
}

#[test]
fn display_path_drives_the_master_filename_heuristic() {
    let dir = TempDir::new().unwrap();
    let p = dir.path().join("x.fits");
    let header_len = write_light_fits(&p, 0);
    let all = std::fs::read(&p).unwrap();
    let plain = Path::new("/nas/night.zip/Lights/L_001.fits");
    let master = Path::new("/nas/night.zip/masterDark_300s.fits");
    assert!(!parse_fits_header_bytes(&all[..header_len], 1, plain, &HeaderFallbackConfig::default()).unwrap().0.is_master);
    assert!(parse_fits_header_bytes(&all[..header_len], 1, master, &HeaderFallbackConfig::default()).unwrap().0.is_master);
}

fn xisf_cards() -> Vec<Card> {
    vec![
        Card::new("OBJECT", CardValue::Str("M33".into())).unwrap(),
        Card::new("IMAGETYP", CardValue::Str("Light".into())).unwrap(),
        Card::new("FILTER", CardValue::Str("OIII".into())).unwrap(),
        Card::new("EXPTIME", CardValue::Real(180.0)).unwrap(),
        Card::new("GAIN", CardValue::Real(100.0)).unwrap(),
        Card::new("XBINNING", CardValue::Integer(1)).unwrap(),
        Card::new("BAYERPAT", CardValue::Str("RGGB".into())).unwrap(),
    ]
}

/// The prelude plus the XML, as `read_headers` returns an `.xisf` entry.
fn xisf_header_bytes(path: &Path) -> Vec<u8> {
    let all = std::fs::read(path).unwrap();
    let len = u32::from_le_bytes([all[8], all[9], all[10], all[11]]) as usize;
    all[..16 + len].to_vec()
}

#[test]
fn xisf_bytes_and_disk_parse_give_identical_frame_header_and_fingerprint() {
    let dir = TempDir::new().unwrap();
    let p = dir.path().join("L.xisf");
    write_xisf_f32(&p, 4, 2, 1, &[0.1; 8], &xisf_cards()).unwrap();
    let disk = (parse_xisf(&p, 9, &HeaderFallbackConfig::default()).unwrap(), extract_xisf_header(&p).unwrap());
    let bytes = xisf_header_bytes(&p);
    let from_bytes = parse_xisf_header_bytes(&bytes, 9, &p, &HeaderFallbackConfig::default()).unwrap();
    assert_same(&disk, &from_bytes);
    assert_eq!(from_bytes.0.filter.as_deref(), Some("OIII"));
    assert_eq!(from_bytes.0.bayerpat.as_deref(), Some("RGGB"));
    // The whole file works too: the length in the prelude bounds the XML.
    let all = std::fs::read(&p).unwrap();
    assert_same(&disk, &parse_xisf_header_bytes(&all, 9, &p, &HeaderFallbackConfig::default()).unwrap());
}

#[test]
fn xisf_fallback_text_and_master_heuristic_use_the_display_path() {
    // Hand-built header with no FITSKeyword element: the writer always emits ROWORDER.
    let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><xisf version=\"1.0\" xmlns=\"http://www.pixinsight.com/xisf\">\
<Image geometry=\"2:2:1\" sampleFormat=\"Float32\" colorSpace=\"Gray\" location=\"attachment:4096:16\"/></xisf>";
    let mut bytes = b"XISF0100".to_vec();
    bytes.extend_from_slice(&(xml.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&[0u8; 4]);
    bytes.extend_from_slice(xml.as_bytes());

    let display = Path::new("/nas/night.zip/Masters/master_flat.xisf");
    let (frame, text) = parse_xisf_header_bytes(&bytes, 1, display, &HeaderFallbackConfig::default()).unwrap();
    assert!(text.contains("/nas/night.zip/Masters/master_flat.xisf"), "{text}");
    assert!(frame.is_master);
    let plain = Path::new("/nas/night.zip/Lights/L_001.xisf");
    assert!(!parse_xisf_header_bytes(&bytes, 1, plain, &HeaderFallbackConfig::default()).unwrap().0.is_master);
}

#[test]
fn xisf_bytes_with_a_bad_prelude_are_refused() {
    let p = Path::new("/z.zip/a.xisf");
    assert!(parse_xisf_header_bytes(&[], 1, p, &HeaderFallbackConfig::default()).is_err());
    assert!(parse_xisf_header_bytes(b"XISF0100", 1, p, &HeaderFallbackConfig::default()).is_err());
    let mut bad_sig = vec![0u8; 32];
    bad_sig[..8].copy_from_slice(b"NOTXISF1");
    assert!(parse_xisf_header_bytes(&bad_sig, 1, p, &HeaderFallbackConfig::default()).unwrap_err().to_string().contains("signature"));
    let mut huge = vec![0u8; 16];
    huge[..8].copy_from_slice(b"XISF0100");
    huge[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(parse_xisf_header_bytes(&huge, 1, p, &HeaderFallbackConfig::default()).unwrap_err().to_string().contains("too large"));
    let mut short = vec![0u8; 20];
    short[..8].copy_from_slice(b"XISF0100");
    short[8..12].copy_from_slice(&100u32.to_le_bytes());
    assert!(parse_xisf_header_bytes(&short, 1, p, &HeaderFallbackConfig::default()).unwrap_err().to_string().contains("truncated"));
}

#[test]
fn zip_header_pass_output_parses_to_the_disk_result() {
    let dir = TempDir::new().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    let fits = src.join("L_001.fits");
    write_light_fits(&fits, 1);
    let xisf = src.join("L_002.xisf");
    write_xisf_f32(&xisf, 4, 2, 1, &[0.1; 8], &xisf_cards()).unwrap();
    let zip: PathBuf = dir.path().join("night.zip");
    build_zip(
        &zip,
        &[
            ZipEntry { source_path: fits.clone(), path_in_zip: "Lights/L_001.fits".into() },
            ZipEntry { source_path: xisf.clone(), path_in_zip: "Lights/L_002.xisf".into() },
        ],
        ArchiveCompression::Deflate,
    )
    .unwrap();

    let (headers, _) =
        crate::zip_store::reader::read_headers(&zip, &["Lights/L_001.fits", "Lights/L_002.xisf"]).unwrap();
    let virt = |e: &str| PathBuf::from(format!("{}{}{}", zip.display(), std::path::MAIN_SEPARATOR, e));

    let fits_bytes = headers[0].1.as_ref().unwrap();
    let from_zip = parse_fits_header_bytes(fits_bytes, 3, &virt("Lights/L_001.fits"), &HeaderFallbackConfig::default()).unwrap();
    assert_same(&parse_fits_with_header(&fits, 3, &HeaderFallbackConfig::default()).unwrap(), &from_zip);

    let xisf_bytes = headers[1].1.as_ref().unwrap();
    let from_zip = parse_xisf_header_bytes(xisf_bytes, 4, &virt("Lights/L_002.xisf"), &HeaderFallbackConfig::default()).unwrap();
    assert_same(&(parse_xisf(&xisf, 4, &HeaderFallbackConfig::default()).unwrap(), extract_xisf_header(&xisf).unwrap()), &from_zip);
}
