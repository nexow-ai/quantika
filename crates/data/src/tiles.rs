//! Map tiles, as web maps cut the world: 256-pixel squares of the Mercator plane, 2^z by 2^z of
//! them at zoom z. From EOX::Maps, which ask for no key, only to be named (see [`Layer::credit`]),
//! and kept on disk for good: a place seen once shows again offline.

use std::path::PathBuf;

/// The maps there are: what each is made of, its base and, over it, labels if it has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    /// Sentinel-2 cloudless 2016, the year EOX released under CC BY 4.0.
    Satellite,
    /// The satellite's labels and borders, over it.
    Labels,
    Streets,
    Terrain,
    /// The Earth at night: NASA's Black Marble.
    Night,
}

impl Layer {
    /// Its name on EOX's server, and the most zoom it has detail for: past it, tiles are the
    /// same pixels made bigger, or missing.
    fn eox(self) -> (&'static str, &'static str, u8) {
        match self {
            Layer::Satellite => ("s2cloudless_3857", "jpg", 14),
            Layer::Labels => ("overlay_bright_3857", "png", 14),
            Layer::Streets => ("osm_3857", "jpg", 16),
            Layer::Terrain => ("terrain-light_3857", "jpg", 15),
            Layer::Night => ("blackmarble_3857", "jpg", 8),
        }
    }

    pub fn most_zoom(self) -> u8 {
        self.eox().2
    }

    /// Who made it, as they ask to be named wherever it shows.
    pub fn credit(self) -> &'static str {
        match self {
            Layer::Satellite | Layer::Labels => {
                "Sentinel-2 cloudless 2016 by EOX, CC BY 4.0 · labels © OpenStreetMap contributors, EOX · maps.eox.at"
            }
            Layer::Streets => "© OpenStreetMap contributors · rendering © EOX · maps.eox.at",
            Layer::Terrain => {
                "Terrain Light: © OpenStreetMap contributors and others · rendering © EOX · maps.eox.at"
            }
            Layer::Night => "Black Marble © NASA · EOX::Maps, maps.eox.at",
        }
    }
}

/// Where tile `z`/`x`/`y` of `layer` is kept.
fn path(layer: Layer, (z, x, y): (u8, u32, u32)) -> PathBuf {
    let (name, ext, _) = layer.eox();
    crate::shared_home()
        .join("tiles")
        .join(name)
        .join(format!("{z}/{x}/{y}.{ext}"))
}

/// Tile `z`/`x`/`y` of `layer`, as it came, a JPEG or a PNG: from disk if it was had before, or
/// else from EOX, then kept.
pub fn tile(layer: Layer, (z, x, y): (u8, u32, u32)) -> Result<Vec<u8>, String> {
    let (name, ext, most) = layer.eox();
    if z > most || x >= 1 << z || y >= 1 << z {
        return Err(format!("{name} has no tile {z}/{x}/{y}"));
    }
    let file = path(layer, (z, x, y));
    if let Ok(bytes) = std::fs::read(&file) {
        return Ok(bytes);
    }
    // WMTS's order: the row, then the column.
    let url = format!("https://tiles.maps.eox.at/wmts/1.0.0/{name}/default/g/{z}/{y}/{x}.{ext}");
    let bytes = crate::curl_out(&["-f", &url]).map_err(|err| format!("EOX: {err}"))?;
    // Written whole then moved in, so another Quantika never reads half of one. If it can't
    // be kept, it's asked for again next time.
    if let Some(dir) = file.parent() {
        let part = file.with_extension(format!("{}.part", std::process::id()));
        let _ = std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::write(&part, &bytes))
            .and_then(|()| std::fs::rename(&part, &file));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_outside_the_world_or_past_a_layer_s_detail_are_never_asked_for() {
        for (layer, at) in [
            (Layer::Night, (9, 0, 0)),
            (Layer::Satellite, (2, 4, 0)),
            (Layer::Streets, (2, 0, 4)),
        ] {
            let said = tile(layer, at).unwrap_err();
            assert!(said.contains("has no tile"), "{said}");
        }
        let kept = path(Layer::Labels, (3, 4, 2));
        assert!(
            kept.ends_with("tiles/overlay_bright_3857/3/4/2.png"),
            "{kept:?}"
        );
    }
}
