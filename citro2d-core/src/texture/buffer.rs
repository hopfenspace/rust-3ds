use crate::texture::TexSize;

/// Calculates the index of a pixel in the buffer layout of a 3ds
///
/// # Arguments
/// - `x` the pixel's x-coordinate
/// - `y` the pixel's y-coordinate
/// - `width` of the texture
pub fn buffer_index(x: u16, y: u16, width: TexSize) -> usize {
    let x = x as usize;
    let y = y as usize;
    let width = width.get() as usize;

    // Starting index of the pixel's tile
    // (The entire image is tiled using 8x8 tiles)
    let tile = ((y >> 3) * (width >> 3) + (x >> 3)) << 6;

    // The pixel's index withing its tile
    // (Within a tile, pixel use the Morton order)
    let within = (x & 1)
        | ((y & 1) << 1)
        | ((x & 2) << 1)
        | ((y & 2) << 2)
        | ((x & 4) << 2)
        | ((y & 4) << 3);

    tile + within
}
