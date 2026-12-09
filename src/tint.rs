//! The plants on an idol take the colours of the biome, as vanilla's grass block and vines do (tools/plants.py). A model
//! face of a plant has a `tintindex`: 0 for moss and grass, 1 for vines.

use mod_api::{TintLayer, VanillaTint};

/// The block whose models have plants. The admin idols have none.
pub const BLOCK: &str = "craftorio_idols:idol";

/// What each tint index takes: the biome's grass colour (not on the bits of a broken idol, which are stone), and the
/// biome's foliage colour.
pub const TINTS: [VanillaTint; 2] = [VanillaTint::GrassBlock, VanillaTint::Foliage];

/// The layers that `register_block_tint_sources` gives for [`BLOCK`].
pub fn layers() -> Vec<TintLayer> {
    TINTS.into_iter().map(TintLayer::from).collect()
}
