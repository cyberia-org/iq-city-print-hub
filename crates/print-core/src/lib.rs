pub const BUSINESS_NAME: &str = "IQ City Print Hub";
pub const CATEGORY: &str = "Print shop";
pub const RATING: &str = "4.6";
pub const ADDRESS: &str = "Mohunbagan Ave, Durgapur, West Bengal 713206";
pub const PLUS_CODE: &str = "H8CP+76 Durgapur, West Bengal";
pub const PHONE_DISPLAY: &str = "098832 31300";
pub const PHONE_HREF: &str = "tel:+919883231300";
pub const HOURS: &str = "6 AM – 2 AM";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/BpTaQtFvfiJQuEwWA";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrintService {
    pub id: u8,
    pub category: &'static str,
    pub title: &'static str,
    pub spec: &'static str,
    pub summary: &'static str,
}

pub const CATEGORIES: &[&str] = &[
    "All",
    "Document Printing",
    "Binding & Thesis",
    "Scan & Copy",
    "Campus & Forms",
];

pub const SERVICES: &[PrintService] = &[
    PrintService {
        id: 1,
        category: "Document Printing",
        title: "High-Speed B&W Laser Prints",
        spec: "A4 / Letter · Single & Duplex · 75–100 GSM",
        summary: "Crisp monochrome lecture notes, lab manuals, and question banks printed cleanly for campus study.",
    },
    PrintService {
        id: 2,
        category: "Document Printing",
        title: "Full-Colour Inkjet & Laser",
        spec: "A4 / A3 · Glossy & Matte Stock",
        summary: "High-saturation medical diagrams, anatomy charts, project figures, and presentation handouts.",
    },
    PrintService {
        id: 3,
        category: "Binding & Thesis",
        title: "Spiral & Wire-O Binding",
        spec: "Clear Front Cover · Up to 400 Sheets",
        summary: "Durable coil binding with protective acetate sheets for semester notes, practicals, and study modules.",
    },
    PrintService {
        id: 4,
        category: "Binding & Thesis",
        title: "Hardbound Project & Thesis",
        spec: "Gold/Silver Foil Spine · Viva Ready",
        summary: "Department-compliant dissertation and internship report binding with custom embossed cover lettering.",
    },
    PrintService {
        id: 5,
        category: "Scan & Copy",
        title: "Bulk Photocopy & Reprographics",
        spec: "Auto-Feed Duplex · Collated Sets",
        summary: "Fast multi-set photocopying for class handouts, reference chapters, and exam prep packets.",
    },
    PrintService {
        id: 6,
        category: "Scan & Copy",
        title: "High-DPI Document Scanning",
        spec: "300–600 DPI · Searchable PDF / JPEG",
        summary: "Clean multi-page flatbed and ADF scanning for certificates, transcripts, and digital submissions.",
    },
    PrintService {
        id: 7,
        category: "Campus & Forms",
        title: "Thermal Lamination & ID Cards",
        spec: "A4 / A3 / Pocket · 125 Micron Pouch",
        summary: "Moisture-sealed lamination for admit cards, clinical schedules, lab passes, and certificates.",
    },
    PrintService {
        id: 8,
        category: "Campus & Forms",
        title: "Late-Night Print Pickup (6 AM–2 AM)",
        spec: "Extended Campus Hours · Mohunbagan Ave",
        summary: "Open early morning through 2 AM for last-minute assignment submissions, clinical logs, and printouts.",
    },
];

fn escape_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn filter_services(category: &str, query: &str) -> Vec<&'static PrintService> {
    let cat_norm = category.trim().to_ascii_lowercase();
    let q_norm = query.trim().to_ascii_lowercase();
    SERVICES
        .iter()
        .filter(|s| {
            cat_norm.is_empty() || cat_norm == "all" || s.category.to_ascii_lowercase() == cat_norm
        })
        .filter(|s| {
            q_norm.is_empty()
                || s.title.to_ascii_lowercase().contains(&q_norm)
                || s.spec.to_ascii_lowercase().contains(&q_norm)
                || s.summary.to_ascii_lowercase().contains(&q_norm)
                || s.category.to_ascii_lowercase().contains(&q_norm)
        })
        .collect()
}

pub fn services_json(category: &str, query: &str) -> String {
    let items = filter_services(category, query);
    let mut json = String::from("[");
    for (idx, s) in items.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"id\":{},\"category\":\"{}\",\"title\":\"{}\",\"spec\":\"{}\",\"summary\":\"{}\"}}",
            s.id,
            escape_json(s.category),
            escape_json(s.title),
            escape_json(s.spec),
            escape_json(s.summary)
        ));
    }
    json.push(']');
    json
}

pub fn queue_summary_json(ids_csv: &str) -> String {
    let mut unique_ids: Vec<u8> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u8>() {
            if SERVICES.iter().any(|s| s.id == id) && !unique_ids.contains(&id) {
                unique_ids.push(id);
            }
        }
    }
    let titles: Vec<String> = unique_ids
        .iter()
        .filter_map(|id| SERVICES.iter().find(|s| s.id == *id))
        .map(|s| format!("\"{}\"", escape_json(s.title)))
        .collect();
    format!(
        "{{\"count\":{},\"items\":[{}]}}",
        unique_ids.len(),
        titles.join(",")
    )
}

pub fn categories_json() -> String {
    let items: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", escape_json(c)))
        .collect();
    format!("[{}]", items.join(","))
}

pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=359 => "xs",
        360..=639 => "mobile",
        640..=1023 => "tablet",
        1024..=1919 => "desktop",
        _ => "ultrawide",
    }
}

pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"category\":\"{}\",\"rating\":\"{}\",\"address\":\"{}\",\"plusCode\":\"{}\",\"phone\":\"{}\",\"phoneHref\":\"{}\",\"hours\":\"{}\",\"mapsUrl\":\"{}\"}}",
        escape_json(BUSINESS_NAME),
        escape_json(CATEGORY),
        escape_json(RATING),
        escape_json(ADDRESS),
        escape_json(PLUS_CODE),
        escape_json(PHONE_DISPLAY),
        escape_json(PHONE_HREF),
        escape_json(HOURS),
        escape_json(MAPS_URL),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_metadata_matches_verified_maps_data() {
        assert_eq!(BUSINESS_NAME, "IQ City Print Hub");
        assert_eq!(CATEGORY, "Print shop");
        assert_eq!(RATING, "4.6");
        assert!(ADDRESS.contains("Mohunbagan Ave"));
        assert!(PLUS_CODE.starts_with("H8CP+76"));
        assert_eq!(PHONE_DISPLAY, "098832 31300");
        assert_eq!(HOURS, "6 AM – 2 AM");
        assert_eq!(MAPS_URL, "https://maps.app.goo.gl/BpTaQtFvfiJQuEwWA");
    }

    #[test]
    fn category_filter_returns_expected_counts() {
        assert_eq!(filter_services("All", "").len(), 8);
        assert_eq!(filter_services("Document Printing", "").len(), 2);
        assert_eq!(filter_services("Binding & Thesis", "").len(), 2);
        assert_eq!(filter_services("Scan & Copy", "").len(), 2);
        assert_eq!(filter_services("Campus & Forms", "").len(), 2);
    }

    #[test]
    fn search_filter_matches_case_insensitively() {
        let spiral = filter_services("All", "spiral");
        assert_eq!(spiral.len(), 1);
        assert_eq!(spiral[0].id, 3);

        let late = filter_services("Campus & Forms", "2 am");
        assert_eq!(late.len(), 1);
        assert_eq!(late[0].id, 8);
    }

    #[test]
    fn queue_summary_deduplicates_and_ignores_invalid_ids() {
        let summary = queue_summary_json("1, 3, 1, 99, abc, 8");
        assert!(summary.contains("\"count\":3"));
        assert!(summary.contains("High-Speed B&W Laser Prints"));
        assert!(summary.contains("Spiral & Wire-O Binding"));
        assert!(summary.contains("Late-Night Print Pickup"));
    }

    #[test]
    fn json_outputs_have_expected_shapes() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.ends_with(']'));
        assert!(cats.contains("\"Binding & Thesis\""));

        let meta = listing_meta_json();
        assert!(meta.starts_with('{') && meta.ends_with('}'));
        assert!(meta.contains("\"phoneHref\":\"tel:+919883231300\""));
    }

    #[test]
    fn viewport_tiers_cover_all_breakpoints() {
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
