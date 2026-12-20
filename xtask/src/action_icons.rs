//! The action list icons: white, one colour, on transparent, as Elgato's plugin guidelines ask.

use std::path::Path;

use anyhow::{bail, Context as _, Result};

pub const ACTION_ICON_DIR: &str = "imgs/actions";

/// The box a drawn icon is designed in, in px at 1x.
const BOX: u32 = 20;
const WHITE: &str = "#ffffff";

enum Art {
    /// A `tools/icons` glyph, made tintable.
    Glyph(&'static str),
    /// The plugin's badge, `tools/brand/emblem.svg`.
    Emblem,
}

/// Each manifest action's icon.
const ICONS: [(&str, Art); 22] = [
    ("trigger", Art::Glyph("9-controls/button.svg")),
    ("state-toggle", Art::Glyph("9-controls/switch.svg")),
    ("gauge", Art::Glyph("9-controls/dial-gauge.svg")),
    ("boost", Art::Glyph("3-flight/cruise.svg")),
    ("master-mode", Art::Glyph("3-flight/chevrons.svg")),
    ("operator-mode", Art::Glyph("4-modes/gunsight.svg")),
    ("quantum-drive", Art::Glyph("2-ship/quantum-drive.svg")),
    ("navigation", Art::Glyph("7-place/pin.svg")),
    ("mission", Art::Glyph("9-controls/flag.svg")),
    ("flight-instrument", Art::Glyph("9-controls/horizon.svg")),
    ("pilot", Art::Glyph("1-player/person.svg")),
    ("ship-status", Art::Glyph("2-ship/ship.svg")),
    ("page-nav", Art::Glyph("9-controls/pages.svg")),
    ("annunciator", Art::Glyph("9-controls/lamp.svg")),
    ("status", Art::Emblem),
    ("encoder-master-mode", Art::Glyph("3-flight/chevrons.svg")),
    ("encoder-instruments", Art::Glyph("9-controls/horizon.svg")),
    ("encoder-navigation", Art::Glyph("7-place/pin.svg")),
    ("encoder-game", Art::Emblem),
    ("encoder-mission", Art::Glyph("9-controls/flag.svg")),
    ("encoder-pilot", Art::Glyph("1-player/person.svg")),
    ("encoder-ship", Art::Glyph("2-ship/ship.svg")),
];

/// The manifest path of an action's icon, extension-less.
#[must_use]
pub fn icon_path(id: &str) -> String {
    format!("{ACTION_ICON_DIR}/{id}")
}

/// Writes every icon at 1x and 2x, replacing the folder.
pub fn write(root: &Path, bundle: &Path) -> Result<usize> {
    let dir = bundle.join(ACTION_ICON_DIR);
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir).with_context(|| format!("clearing {}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    for (id, art) in &ICONS {
        let svg = compose(root, art).with_context(|| format!("the {id} action icon"))?;
        for (suffix, size) in [("", BOX), ("@2x", 2 * BOX)] {
            let out = dir.join(format!("{id}{suffix}.png"));
            std::fs::write(&out, render(&svg, size)?)
                .with_context(|| format!("writing {}", out.display()))?;
        }
    }
    Ok(ICONS.len())
}

fn compose(root: &Path, art: &Art) -> Result<String> {
    let open = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{BOX}" height="{BOX}" viewBox="0 0 {BOX} {BOX}">"#
    );
    let body = match art {
        Art::Glyph(path) => nested(&crate::icons::tintable(&read(
            root,
            &format!("tools/icons/{path}"),
        )?))?,
        Art::Emblem => nested(&read(root, "tools/brand/emblem.svg")?)?,
    };
    Ok(format!("{open}{body}</svg>"))
}

fn read(root: &Path, relative: &str) -> Result<String> {
    std::fs::read_to_string(root.join(relative)).with_context(|| format!("reading {relative}"))
}

/// The source's shapes fitted into the box with a pixel of margin, every colour white.
fn nested(source: &str) -> Result<String> {
    let Some(at) = source.find("<svg") else {
        bail!("not an <svg> document");
    };
    let rest = &source[at + 4..];
    Ok(format!(
        r#"<svg x="1" y="1" width="{side}" height="{side}" fill="{WHITE}" color="{WHITE}"{rest}"#,
        side = BOX - 2,
    )
    .replace(&format!("fill=\"{}\"", crate::icons::PREVIEW), "")
    .replace(&format!("color=\"{}\"", crate::icons::PREVIEW), ""))
}

fn render(svg: &str, size: u32) -> Result<Vec<u8>> {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
        .context("an action icon is not valid SVG")?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size).context("allocating a surface")?;
    let scale = size as f32 / BOX as f32;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().context("encoding an action icon")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_manifest_action_has_an_icon_and_no_icon_is_spare() {
        let ids: Vec<&str> = ICONS.iter().map(|(id, _)| *id).collect();
        let actions = crate::manifest::action_ids();
        assert_eq!(ids.len(), actions.len());
        for id in actions {
            assert!(ids.contains(&id), "{id} has no action icon");
        }
    }

    #[test]
    fn every_icon_is_white_on_transparent_and_draws_something() {
        let root = crate::root();
        for (id, art) in &ICONS {
            let svg = compose(&root, art).expect("composes");
            let png = render(&svg, 2 * BOX).expect("renders");
            let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("a png");
            let mut inked = 0;
            for pixel in pixmap.pixels() {
                let colour = pixel.demultiply();
                if colour.alpha() < 64 {
                    continue;
                }
                inked += 1;
                assert!(
                    colour.red() > 250 && colour.green() > 250 && colour.blue() > 250,
                    "{id} draws a colour that is not white: {colour:?}"
                );
            }
            assert!(inked > 40, "{id} draws almost nothing");
            let corner = pixmap.pixel(0, 0).expect("in bounds");
            assert_eq!(corner.alpha(), 0, "{id} has a background");
        }
    }
}
