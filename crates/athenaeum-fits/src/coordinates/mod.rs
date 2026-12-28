// Coordinate parsing and conversion utilities for astronomical coordinates

use anyhow::{anyhow, Result};

/// Parse Right Ascension from sexagesimal string to decimal degrees
/// Accepts formats like "HH:MM:SS.sss" or "HH MM SS.sss"
/// RA range: 0-24 hours -> 0-360 degrees
pub fn parse_ra_sexagesimal(ra_str: &str) -> Result<f64> {
    let parts: Vec<&str> = ra_str
        .trim()
        .split(|c: char| c == ':' || c == ' ')
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() < 2 || parts.len() > 3 {
        return Err(anyhow!("Invalid RA format: {}", ra_str));
    }

    let hours: f64 = parts[0]
        .parse()
        .map_err(|_| anyhow!("Invalid hours in RA: {}", parts[0]))?;
    let minutes: f64 = parts[1]
        .parse()
        .map_err(|_| anyhow!("Invalid minutes in RA: {}", parts[1]))?;
    let seconds: f64 = if parts.len() == 3 {
        parts[2]
            .parse()
            .map_err(|_| anyhow!("Invalid seconds in RA: {}", parts[2]))?
    } else {
        0.0
    };

    // Validate ranges
    if hours < 0.0 || hours >= 24.0 {
        return Err(anyhow!("RA hours out of range [0, 24): {}", hours));
    }
    if minutes < 0.0 || minutes >= 60.0 {
        return Err(anyhow!("RA minutes out of range [0, 60): {}", minutes));
    }
    if seconds < 0.0 || seconds > 60.0 {
        return Err(anyhow!("RA seconds out of range [0, 60]: {}", seconds));
    }
    let (minutes, seconds) = carry_60(minutes, seconds);

    // Convert to degrees (15 degrees per hour)
    let degrees = (hours + minutes / 60.0 + seconds / 3600.0) * 15.0;
    Ok(if degrees == 360.0 { 0.0 } else { degrees })
}

/// Parse Declination from sexagesimal string to decimal degrees
/// Accepts formats like "±DD:MM:SS.sss" or "±DD MM SS.sss"
/// Dec range: -90 to +90 degrees
pub fn parse_dec_sexagesimal(dec_str: &str) -> Result<f64> {
    let trimmed = dec_str.trim();

    // Determine sign
    let (sign, rest) = if trimmed.starts_with('-') {
        (-1.0, &trimmed[1..])
    } else if trimmed.starts_with('+') {
        (1.0, &trimmed[1..])
    } else {
        (1.0, trimmed)
    };

    let parts: Vec<&str> = rest
        .split(|c: char| c == ':' || c == ' ')
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() < 2 || parts.len() > 3 {
        return Err(anyhow!("Invalid Dec format: {}", dec_str));
    }

    let degrees: f64 = parts[0]
        .parse()
        .map_err(|_| anyhow!("Invalid degrees in Dec: {}", parts[0]))?;
    let minutes: f64 = parts[1]
        .parse()
        .map_err(|_| anyhow!("Invalid arcminutes in Dec: {}", parts[1]))?;
    let seconds: f64 = if parts.len() == 3 {
        parts[2]
            .parse()
            .map_err(|_| anyhow!("Invalid arcseconds in Dec: {}", parts[2]))?
    } else {
        0.0
    };

    // Validate ranges
    if degrees < 0.0 || degrees > 90.0 {
        return Err(anyhow!("Dec degrees out of range [0, 90]: {}", degrees));
    }
    if minutes < 0.0 || minutes >= 60.0 {
        return Err(anyhow!("Dec arcminutes out of range [0, 60): {}", minutes));
    }
    if seconds < 0.0 || seconds > 60.0 {
        return Err(anyhow!("Dec arcseconds out of range [0, 60]: {}", seconds));
    }
    let (minutes, seconds) = carry_60(minutes, seconds);

    // Convert to decimal degrees
    let decimal = degrees + minutes / 60.0 + seconds / 3600.0;
    Ok(sign * decimal)
}

/// Seconds of 60.0 are the next minute: earlier versions wrote them into catalog rows, as some programs do into headers.
fn carry_60(minutes: f64, seconds: f64) -> (f64, f64) {
    if seconds == 60.0 { (minutes + 1.0, 0.0) } else { (minutes, seconds) }
}

/// Hours or degrees, minutes and seconds as they are printed, with one decimal: seconds that round to 60.0 go up.
fn carry_printed(whole: f64, minutes: f64, seconds: f64) -> (f64, f64, f64) {
    if format!("{seconds:.1}") != "60.0" {
        (whole, minutes, seconds)
    } else if minutes < 59.0 {
        (whole, minutes + 1.0, 0.0)
    } else {
        (whole + 1.0, 0.0, 0.0)
    }
}

/// Format decimal degrees RA to sexagesimal string (HH:MM:SS.s)
pub fn format_ra_sexagesimal(degrees: f64) -> String {
    let hours = degrees / 15.0;
    let h = hours.floor();
    let minutes = (hours - h) * 60.0;
    let m = minutes.floor();
    let seconds = (minutes - m) * 60.0;
    let (h, m, seconds) = match carry_printed(h, m, seconds) {
        (up, m, s) if up == 24.0 && h < 24.0 => (0.0, m, s),
        carried => carried,
    };

    format!("{:02.0}:{:02.0}:{:04.1}", h, m, seconds)
}

/// Format decimal degrees Dec to sexagesimal string (±DD:MM:SS.s)
pub fn format_dec_sexagesimal(degrees: f64) -> String {
    let sign = if degrees < 0.0 { "-" } else { "+" };
    let abs_degrees = degrees.abs();
    let d = abs_degrees.floor();
    let minutes = (abs_degrees - d) * 60.0;
    let m = minutes.floor();
    let seconds = (minutes - m) * 60.0;
    let (d, m, seconds) = carry_printed(d, m, seconds);

    format!("{}{:02.0}:{:02.0}:{:04.1}", sign, d, m, seconds)
}

/// Calculate great-circle angular distance between two points using spherical law of cosines
/// More numerically stable than haversine for most astronomical use cases
/// Input: RA and Dec in decimal degrees
/// Output: Angular separation in degrees
pub fn angular_distance(ra1_deg: f64, dec1_deg: f64, ra2_deg: f64, dec2_deg: f64) -> f64 {
    // Convert to radians
    let ra1 = ra1_deg.to_radians();
    let dec1 = dec1_deg.to_radians();
    let ra2 = ra2_deg.to_radians();
    let dec2 = dec2_deg.to_radians();

    // Spherical law of cosines
    let cos_angle = dec1.sin() * dec2.sin() + dec1.cos() * dec2.cos() * (ra2 - ra1).cos();

    // Clamp to [-1, 1] to handle floating point errors
    let cos_angle = cos_angle.clamp(-1.0, 1.0);

    // Return in degrees
    cos_angle.acos().to_degrees()
}

/// Convert 3D Cartesian unit vector to RA/Dec (degrees)
pub fn cartesian_to_radec(x: f64, y: f64, z: f64) -> (f64, f64) {
    let dec_rad = z.asin();
    let ra_rad = y.atan2(x);

    let ra_deg = ra_rad.to_degrees();
    let dec_deg = dec_rad.to_degrees();

    // Normalize RA to [0, 360)
    let ra_normalized = if ra_deg < 0.0 { ra_deg + 360.0 } else { ra_deg };

    (ra_normalized, dec_deg)
}

/// Convert RA/Dec (degrees) to 3D Cartesian unit vector
pub fn radec_to_cartesian(ra_deg: f64, dec_deg: f64) -> (f64, f64, f64) {
    let ra_rad = ra_deg.to_radians();
    let dec_rad = dec_deg.to_radians();

    let x = dec_rad.cos() * ra_rad.cos();
    let y = dec_rad.cos() * ra_rad.sin();
    let z = dec_rad.sin();

    (x, y, z)
}

/// Calculate spherical mean of multiple RA/Dec positions
/// This is more accurate than arithmetic mean for spherical coordinates
/// Input: Vector of (RA, Dec) pairs in decimal degrees
/// Output: Mean (RA, Dec) in decimal degrees
pub fn spherical_mean(coords: &[(f64, f64)]) -> Result<(f64, f64)> {
    if coords.is_empty() {
        return Err(anyhow!("Cannot compute mean of empty coordinate list"));
    }

    // Convert all to Cartesian unit vectors and sum
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut sum_z = 0.0;

    for &(ra, dec) in coords {
        let (x, y, z) = radec_to_cartesian(ra, dec);
        sum_x += x;
        sum_y += y;
        sum_z += z;
    }

    // Normalize the sum vector
    let magnitude = (sum_x.powi(2) + sum_y.powi(2) + sum_z.powi(2)).sqrt();

    if magnitude < 1e-10 {
        return Err(anyhow!(
            "Coordinates are too dispersed to compute a meaningful mean"
        ));
    }

    let mean_x = sum_x / magnitude;
    let mean_y = sum_y / magnitude;
    let mean_z = sum_z / magnitude;

    // Convert back to RA/Dec
    Ok(cartesian_to_radec(mean_x, mean_y, mean_z))
}

/// Normalize RA to [0, 360) range
pub fn normalize_ra(ra_deg: f64) -> f64 {
    let mut normalized = ra_deg % 360.0;
    if normalized < 0.0 {
        normalized += 360.0;
    }
    normalized
}

/// Normalize Dec to [-90, 90] range
pub fn normalize_dec(dec_deg: f64) -> f64 {
    dec_deg.clamp(-90.0, 90.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ra_sexagesimal() {
        // Test basic format
        let ra = parse_ra_sexagesimal("12:30:45.5").unwrap();
        assert!((ra - 187.689583).abs() < 0.0001);

        // Test without seconds
        let ra = parse_ra_sexagesimal("12:30").unwrap();
        assert!((ra - 187.5).abs() < 0.0001);

        // Test with spaces
        let ra = parse_ra_sexagesimal("12 30 45.5").unwrap();
        assert!((ra - 187.689583).abs() < 0.0001);
    }

    #[test]
    fn test_parse_dec_sexagesimal() {
        // Test positive
        let dec = parse_dec_sexagesimal("+45:30:15.5").unwrap();
        assert!((dec - 45.504306).abs() < 0.0001);

        // Test negative
        let dec = parse_dec_sexagesimal("-45:30:15.5").unwrap();
        assert!((dec + 45.504306).abs() < 0.0001);

        // Test without sign
        let dec = parse_dec_sexagesimal("45:30:15.5").unwrap();
        assert!((dec - 45.504306).abs() < 0.0001);
    }

    #[test]
    fn test_format_roundtrip() {
        let ra_deg = 187.689583;
        let formatted = format_ra_sexagesimal(ra_deg);
        let parsed = parse_ra_sexagesimal(&formatted).unwrap();
        assert!((parsed - ra_deg).abs() < 0.01); // Within 0.01 degrees
    }

    #[test]
    fn seconds_that_round_to_60_carry() {
        // 59.96 seconds, as degrees
        let ra = |h: f64, m: f64| (h + m / 60.0 + 59.96 / 3600.0) * 15.0;
        assert_eq!(format_ra_sexagesimal(ra(3.0, 46.0)), "03:47:00.0");
        assert_eq!(format_ra_sexagesimal(ra(3.0, 59.0)), "04:00:00.0");
        assert_eq!(format_ra_sexagesimal(ra(23.0, 59.0)), "00:00:00.0");
        let dec = |d: f64, m: f64| d + m / 60.0 + 59.96 / 3600.0;
        assert_eq!(format_dec_sexagesimal(dec(24.0, 6.0)), "+24:07:00.0");
        assert_eq!(format_dec_sexagesimal(-dec(24.0, 59.0)), "-25:00:00.0");
        assert_eq!(format_dec_sexagesimal(dec(89.0, 59.0)), "+90:00:00.0");
        assert_eq!(format_dec_sexagesimal(-dec(89.0, 59.0)), "-90:00:00.0");
    }

    /// Every other value prints as it always did: rows hold these strings.
    #[test]
    fn values_that_do_not_round_to_60_print_as_before() {
        let before = |x: f64| {
            let whole = x.floor();
            let minutes = (x - whole) * 60.0;
            format!("{:02.0}:{:02.0}:{:04.1}", whole, minutes.floor(), (minutes - minutes.floor()) * 60.0)
        };
        let mut carried = 0;
        for i in 0..200_000 {
            let ra = i as f64 * 0.001_799_37;
            let dec = i as f64 * 0.000_449_93;
            let (old_ra, old_dec) = (before(ra / 15.0), before(dec));
            let (new_ra, new_dec) = (format_ra_sexagesimal(ra), format_dec_sexagesimal(-dec));
            if old_ra.ends_with("60.0") || old_dec.ends_with("60.0") {
                carried += 1;
            }
            assert!(new_ra == old_ra || old_ra.ends_with("60.0"), "{ra}: {old_ra} {new_ra}");
            let sign = if dec > 0.0 { "-" } else { "+" };
            assert!(new_dec == format!("{sign}{old_dec}") || old_dec.ends_with("60.0"), "{dec}: {old_dec} {new_dec}");
            let far = |a: f64, b: f64| (a - b).abs().min(360.0 - (a - b).abs()) > 0.05 / 240.0 + 1e-9;
            assert!(!far(parse_ra_sexagesimal(&new_ra).unwrap(), ra), "{ra}: {new_ra}");
            assert!(!far(parse_dec_sexagesimal(&new_dec).unwrap(), -dec), "{dec}: {new_dec}");
        }
        assert!(carried > 0);
    }

    /// Catalog rows and headers written before the carry hold these.
    #[test]
    fn sixty_seconds_are_read_as_the_carry() {
        assert_eq!(parse_ra_sexagesimal("03:46:60.0").unwrap(), parse_ra_sexagesimal("03:47:00.0").unwrap());
        assert_eq!(parse_ra_sexagesimal("03 59 60").unwrap(), 60.0);
        assert_eq!(parse_ra_sexagesimal("23:59:60.0").unwrap(), 0.0);
        assert_eq!(parse_dec_sexagesimal("+24:06:60.0").unwrap(), parse_dec_sexagesimal("+24:07:00.0").unwrap());
        assert_eq!(parse_dec_sexagesimal("-24:59:60.0").unwrap(), -25.0);
        assert_eq!(parse_dec_sexagesimal("-89:59:60.0").unwrap(), -90.0);
        for wrong in ["03:46:60.1", "03:60:00.0", "24:00:00.0", "03:46:-1"] {
            assert!(parse_ra_sexagesimal(wrong).is_err(), "{wrong}");
        }
        for wrong in ["+24:06:60.1", "+24:60:00.0", "+91:00:00.0"] {
            assert!(parse_dec_sexagesimal(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn test_angular_distance() {
        // Same point
        let dist = angular_distance(0.0, 0.0, 0.0, 0.0);
        assert!(dist.abs() < 1e-10);

        // 90 degrees apart
        let dist = angular_distance(0.0, 0.0, 90.0, 0.0);
        assert!((dist - 90.0).abs() < 0.001);

        // Pole to equator
        let dist = angular_distance(0.0, 90.0, 0.0, 0.0);
        assert!((dist - 90.0).abs() < 0.001);
    }

    #[test]
    fn test_spherical_mean() {
        // Test mean of two points
        let coords = vec![(0.0, 0.0), (10.0, 0.0)];
        let (ra, dec) = spherical_mean(&coords).unwrap();
        assert!((ra - 5.0).abs() < 0.1);
        assert!(dec.abs() < 0.1);

        // Test mean around north pole
        let coords = vec![(0.0, 89.0), (90.0, 89.0), (180.0, 89.0), (270.0, 89.0)];
        let (_, dec) = spherical_mean(&coords).unwrap();
        assert!(dec > 88.0); // Should be close to pole
    }

    #[test]
    fn test_cartesian_roundtrip() {
        let ra = 123.456;
        let dec = 45.678;
        let (x, y, z) = radec_to_cartesian(ra, dec);
        let (ra2, dec2) = cartesian_to_radec(x, y, z);
        assert!((ra - ra2).abs() < 0.0001);
        assert!((dec - dec2).abs() < 0.0001);
    }

    #[test]
    fn test_normalize_ra() {
        assert!((normalize_ra(370.0) - 10.0).abs() < 1e-10);
        assert!((normalize_ra(-10.0) - 350.0).abs() < 1e-10);
        assert!((normalize_ra(180.0) - 180.0).abs() < 1e-10);
    }

    #[test]
    fn test_normalize_dec() {
        assert_eq!(normalize_dec(95.0), 90.0);
        assert_eq!(normalize_dec(-95.0), -90.0);
        assert_eq!(normalize_dec(45.0), 45.0);
    }
}
