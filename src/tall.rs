//! What an idol has over two blocks (ears, horns). Vanilla's model boxes end at 32 pixels, so the generator writes the
//! rest of a model as quads, and this mod's model loader hands them to the game.

use mod_api::{ModelLoaderQuad, Tag};

pub const LOADER: &str = "craftorio_idols:tall";

fn number(tag: &Tag) -> f32 {
    match tag {
        Tag::Byte(n) => f32::from(*n),
        Tag::Short(n) => f32::from(*n),
        Tag::Int(n) => *n as f32,
        Tag::Float(bits) => f32::from_bits(*bits),
        Tag::Double(bits) => f64::from_bits(*bits) as f32,
        _ => 0.0,
    }
}

/// A list of 4 points of `N` numbers.
fn points<const N: usize>(tag: Option<&Tag>) -> Option<[[f32; N]; 4]> {
    let Tag::List(points) = tag? else { return None };
    let mut out = [[0.0; N]; 4];
    for (point, to) in points.iter().zip(&mut out) {
        let Tag::List(numbers) = point else { return None };
        *to = std::array::from_fn(|i| numbers.get(i).map_or(0.0, number));
    }
    Some(out)
}

/// The quads of a model (`quads` in its JSON).
pub fn quads(config: &Tag) -> Vec<ModelLoaderQuad> {
    let Tag::Compound(model) = config else {
        return Vec::new();
    };
    let Some(Tag::List(quads)) = model.get(&"quads".into()) else {
        return Vec::new();
    };
    let read = |quad: &Tag| {
        let Tag::Compound(quad) = quad else { return None };
        let Some(Tag::String(texture)) = quad.get(&"texture".into()) else {
            return None;
        };
        Some(ModelLoaderQuad {
            positions: points(quad.get(&"positions".into()))?,
            uvs: points(quad.get(&"uvs".into()))?,
            texture: texture.to_string().ok()?,
            cull: None,
            tint_index: -1,
            shade: true,
        })
    };
    quads.iter().filter_map(read).collect()
}
