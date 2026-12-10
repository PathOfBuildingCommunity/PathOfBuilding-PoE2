//! The passive skill graph (`.psg`, version 3): class start nodes, then groups
//! of nodes with their orbit placement and connections.

use anyhow::{Result, bail};

pub struct Psg {
    pub passives: Vec<f64>,
    pub groups: Vec<Group>,
}

pub struct Group {
    pub x: f64,
    pub y: f64,
    pub passives: Vec<Passive>,
}

pub struct Passive {
    pub id: f64,
    pub radius: f64,
    pub position: f64,
    /// `(id, radius)`; a negative radius curves the other way.
    pub connections: Vec<(f64, f64)>,
}

/// `None` for an unsupported version.
pub fn parse(bytes: &[u8]) -> Result<Option<Psg>> {
    let mut r = Reader { b: bytes, i: 0 };
    if r.uint16()? != 3 {
        return Ok(None);
    }
    r.skip(11)?;
    let passive_count = r.int()?;
    let mut passives = Vec::new();
    for _ in 0..passive_count.max(0.0) as usize {
        passives.push(r.long()?);
    }
    let group_count = r.int()?;
    let mut groups = Vec::new();
    for _ in 0..group_count.max(0.0) as usize {
        let x = to_float(r.int()?);
        let y = to_float(r.int()?);
        r.skip(4 + 4 + 1)?;
        let mut group = Group { x, y, passives: Vec::new() };
        for _ in 0..r.int()?.max(0.0) as usize {
            let (id, radius, position) = (r.int()?, r.int()?, r.int()?);
            let mut connections = Vec::new();
            for _ in 0..r.int()?.max(0.0) as usize {
                connections.push((r.int()?, r.int()?));
            }
            group.passives.push(Passive { id, radius, position, connections });
        }
        groups.push(group);
    }
    Ok(Some(Psg { passives, groups }))
}

/// The script's bit-by-bit float decode: exponent 0 reads as (signed) zero and
/// exponent 255 as a large finite number rather than infinity/NaN.
fn to_float(int: f64) -> f64 {
    let bits = int as i32 as u32;
    let sign = if bits >> 31 == 1 { -1.0 } else { 1.0 };
    let exp = ((bits >> 23) & 0xff) as i32 - 127;
    if exp == -127 {
        return 0.0 * sign;
    }
    let mantissa = 1.0 + (bits & 0x7f_ffff) as f64 / 8_388_608.0;
    sign * mantissa * 2f64.powi(exp)
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        let Some(s) = self.b.get(self.i..self.i + n) else { bail!("truncated passive skill graph") };
        self.i += n;
        Ok(s)
    }

    fn skip(&mut self, n: usize) -> Result<()> {
        self.take(n).map(|_| ())
    }

    fn uint16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into()?))
    }

    /// `bytesToInt`: signed 32-bit.
    fn int(&mut self) -> Result<f64> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into()?) as f64)
    }

    /// Summed in doubles byte by byte, as the script does.
    fn long(&mut self) -> Result<f64> {
        let b = self.take(8)?;
        let mut v = 0.0;
        let mut scale = 1.0;
        for &byte in b {
            v += byte as f64 * scale;
            scale *= 256.0;
        }
        Ok(v)
    }
}
