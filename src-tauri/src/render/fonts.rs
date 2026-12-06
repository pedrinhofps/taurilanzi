use std::sync::Arc;

use resvg::usvg::fontdb::{Database, Family, Query};

pub const DEFAULT_FAMILY: &str = "Inter";

const BUNDLED: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/inter/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/inter/Inter-Medium.ttf"),
    include_bytes!("../../assets/fonts/inter/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/inter/Inter-Bold.ttf"),
    include_bytes!("../../assets/fonts/inter/Inter-Black.ttf"),
];

/// Bundled fonts always available, plus the fonts installed on the system.
pub fn load(include_system: bool) -> Arc<Database> {
    let mut db = Database::new();
    for font in BUNDLED {
        db.load_font_data(font.to_vec());
    }
    if include_system {
        db.load_system_fonts();
    }
    if db
        .query(&Query {
            families: &[Family::SansSerif],
            ..Query::default()
        })
        .is_none()
    {
        db.set_sans_serif_family(DEFAULT_FAMILY);
    }
    Arc::new(db)
}

pub fn families(db: &Database) -> Vec<String> {
    let mut names: Vec<String> = db
        .faces()
        .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_font_stack_renders_when_only_bundled_fonts_are_available() {
        let fonts = load(false);
        let svg = |family| {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="60" height="24"><text y="20" fill="white" font-family="{family}">99%</text></svg>"#
            )
        };
        let fallback = super::super::rasterize::to_png(
            &svg("&quot;Arial&quot;, sans-serif"),
            (60, 24),
            &fonts,
        )
        .unwrap();
        let inter =
            super::super::rasterize::to_png(&svg(DEFAULT_FAMILY), (60, 24), &fonts).unwrap();
        assert_eq!(fallback, inter);
    }
}
