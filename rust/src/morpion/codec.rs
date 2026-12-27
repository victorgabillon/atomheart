use super::{
    Action, ActionMode, CoordinateMode, Identity, Line, Morpion, MorpionError, Point, State,
    Variant,
};
use valanga::StateCodec;

impl StateCodec for Morpion {
    type DecodeError = MorpionError;
    fn codec_id(&self) -> &'static str {
        match (self.coordinates, self.actions) {
            (CoordinateMode::Raw, ActionMode::Raw) => "atomheart/morpion/i32/raw/raw/v1",
            (CoordinateMode::Raw, ActionMode::Representatives) => {
                "atomheart/morpion/i32/raw/representatives/v1"
            }
            (CoordinateMode::Canonical, ActionMode::Raw) => {
                "atomheart/morpion/i32/rooted-d4/raw/v1"
            }
            (CoordinateMode::Canonical, ActionMode::Representatives) => {
                "atomheart/morpion/i32/rooted-d4/representatives/v1"
            }
        }
    }
    fn encode_state(&self, state: &State) -> Vec<u8> {
        self.encode_identity(&state.identity)
    }
    fn encode_identity(&self, key: &Identity) -> Vec<u8> {
        let mut bytes = b"MRP1".to_vec();
        bytes.push(match key.variant {
            Variant::Touching5T => 0,
            Variant::Disjoint5D => 1,
        });
        bytes.extend_from_slice(&(key.points.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&(key.lines.len() as u64).to_le_bytes());
        for point in &key.points {
            write_point(&mut bytes, *point);
        }
        for line in &key.lines {
            write_point(&mut bytes, line.start());
            write_point(&mut bytes, line.end());
        }
        bytes
    }
    fn encode_action(&self, action: &Action) -> Vec<u8> {
        let mut bytes = vec![action.direction().index()];
        write_point(&mut bytes, action.start());
        bytes.push(action.missing_index());
        bytes
    }
    fn decode_state(&self, bytes: &[u8]) -> Result<State, MorpionError> {
        let mut reader = Reader(bytes);
        if reader.take::<4>()? != *b"MRP1" {
            return Err(MorpionError::InvalidEncoding);
        }
        let variant = match reader.take::<1>()?[0] {
            0 => Variant::Touching5T,
            1 => Variant::Disjoint5D,
            _ => return Err(MorpionError::InvalidEncoding),
        };
        let point_count = usize::try_from(u64::from_le_bytes(reader.take()?))
            .map_err(|_| MorpionError::InvalidEncoding)?;
        let line_count = usize::try_from(u64::from_le_bytes(reader.take()?))
            .map_err(|_| MorpionError::InvalidEncoding)?;
        let point_bytes = point_count
            .checked_mul(8)
            .ok_or(MorpionError::InvalidEncoding)?;
        let line_bytes = line_count
            .checked_mul(16)
            .ok_or(MorpionError::InvalidEncoding)?;
        if point_bytes.checked_add(line_bytes) != Some(reader.0.len()) {
            return Err(MorpionError::InvalidEncoding);
        }
        let mut points = Vec::with_capacity(point_count);
        for _ in 0..point_count {
            points.push(reader.point()?);
        }
        let mut lines = Vec::with_capacity(line_count);
        for _ in 0..line_count {
            let a = reader.point()?;
            let b = reader.point()?;
            if a >= b {
                return Err(MorpionError::InvalidEncoding);
            }
            lines.push(Line::new(a, b).map_err(|_| MorpionError::InvalidEncoding)?);
        }
        if points.windows(2).any(|p| p[0] >= p[1]) || lines.windows(2).any(|p| p[0] >= p[1]) {
            return Err(MorpionError::InvalidEncoding);
        }
        State::from_geometry(variant, points, lines).map_err(|_| MorpionError::InvalidEncoding)
    }
}
fn write_point(bytes: &mut Vec<u8>, point: Point) {
    bytes.extend_from_slice(&point.0.to_le_bytes());
    bytes.extend_from_slice(&point.1.to_le_bytes());
}
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], MorpionError> {
        let bytes = self.0.get(..N).ok_or(MorpionError::InvalidEncoding)?;
        let result = bytes
            .try_into()
            .map_err(|_| MorpionError::InvalidEncoding)?;
        self.0 = &self.0[N..];
        Ok(result)
    }
    fn point(&mut self) -> Result<Point, MorpionError> {
        Ok((
            i32::from_le_bytes(self.take()?),
            i32::from_le_bytes(self.take()?),
        ))
    }
}
