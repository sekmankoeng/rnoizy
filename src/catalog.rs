#[derive(Debug)]
pub struct Sound {
    pub slug: &'static str,
    pub title: &'static str,
    pub data: &'static [u8],
}

pub struct Category {
    pub name: &'static str,
    pub sounds: &'static [&'static str],
}

macro_rules! embedded_sound {
    ($slug:literal, $title:literal) => {
        Sound {
            slug: $slug,
            title: $title,
            data: include_bytes!(concat!("../sounds/", $slug, ".ogg")),
        }
    };
}

pub static SOUNDS: &[Sound] = &[
    embedded_sound!("brown-noise", "Brown Noise"),
    embedded_sound!("pink-noise", "Pink Noise"),
    embedded_sound!("white-noise", "White Noise"),
    embedded_sound!("brook", "Brook"),
    embedded_sound!("creek", "Creek"),
    embedded_sound!("stream", "Stream"),
    embedded_sound!("close-waterfall", "Close Waterfall"),
    embedded_sound!("distant-waterfall", "Distant Waterfall"),
    embedded_sound!("calm-shore", "Calm Shore"),
    embedded_sound!("shore", "Shore"),
    embedded_sound!("wild-shore", "Wild Shore"),
    embedded_sound!("ocean-waves", "Ocean Waves"),
    embedded_sound!("large-waves", "Large Waves"),
    embedded_sound!("rain-drops", "Rain Drops"),
    embedded_sound!("pouring-rain", "Pouring Rain"),
    embedded_sound!("distant-thunder", "Distant Thunder"),
    embedded_sound!("closer-thunder", "Closer Thunder"),
    embedded_sound!("coastal-wind", "Coastal Wind"),
    embedded_sound!("forest-wind", "Forest Wind"),
    embedded_sound!("autumn-breeze", "Autumn Breeze"),
    embedded_sound!("birds", "Birds"),
    embedded_sound!("frogs", "Frogs"),
    embedded_sound!("summer-night", "Summer Night"),
    embedded_sound!("heat-wave", "Heat Wave"),
    embedded_sound!("coffee-house", "Coffee House"),
    embedded_sound!("cocktail-voices", "Cocktail Voices"),
    embedded_sound!("meditation-time", "Meditation Time"),
    embedded_sound!("wind-chimes", "Wind Chimes"),
    embedded_sound!("bonfire", "Bonfire"),
    embedded_sound!("fan-noise", "Fan Noise"),
];

pub static CATEGORIES: &[Category] = &[
    Category {
        name: "Noise Sounds",
        sounds: &["brown-noise", "pink-noise", "white-noise"],
    },
    Category {
        name: "Water Sounds",
        sounds: &["brook", "creek", "stream", "close-waterfall", "distant-waterfall"],
    },
    Category {
        name: "Coastal & Ocean",
        sounds: &["calm-shore", "shore", "wild-shore", "ocean-waves", "large-waves"],
    },
    Category {
        name: "Rain Sounds",
        sounds: &["rain-drops", "pouring-rain"],
    },
    Category {
        name: "Thunderstorms",
        sounds: &["distant-thunder", "closer-thunder"],
    },
    Category {
        name: "Types of Winds",
        sounds: &["coastal-wind", "forest-wind", "autumn-breeze"],
    },
    Category {
        name: "Nature Sounds",
        sounds: &["birds", "frogs", "summer-night", "heat-wave"],
    },
    Category {
        name: "Social Settings",
        sounds: &["coffee-house", "cocktail-voices"],
    },
    Category {
        name: "Relaxation",
        sounds: &["meditation-time", "wind-chimes"],
    },
    Category {
        name: "Other",
        sounds: &["bonfire", "fan-noise"],
    },
];

pub fn sound_by_slug(slug: &str) -> Option<&'static Sound> {
    SOUNDS.iter().find(|sound| sound.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_sound_exists_in_catalog() {
        for category in CATEGORIES {
            assert!(!category.sounds.is_empty(), "{} is empty", category.name);
            for slug in category.sounds {
                assert!(
                    sound_by_slug(slug).is_some(),
                    "{} references missing sound {}",
                    category.name,
                    slug
                );
            }
        }
    }

    #[test]
    fn every_catalog_sound_is_in_a_category() {
        for sound in SOUNDS {
            let listed = CATEGORIES
                .iter()
                .any(|category| category.sounds.contains(&sound.slug));
            assert!(listed, "{} is not in any category", sound.slug);
        }
    }

    #[test]
    fn slugs_and_titles_are_unique() {
        for (index, sound) in SOUNDS.iter().enumerate() {
            for other in &SOUNDS[index + 1..] {
                assert_ne!(sound.slug, other.slug);
                assert_ne!(sound.title, other.title);
            }
        }
    }

    #[test]
    fn embedded_sounds_are_ogg_vorbis() {
        for sound in SOUNDS {
            assert!(
                sound.data.starts_with(b"OggS"),
                "{} is not an OGG file",
                sound.slug
            );
        }
    }
}
