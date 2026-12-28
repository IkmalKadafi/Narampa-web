use crate::content::SiteData;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct PreflightRequest {
    pub brand_name: Option<String>,
    pub package_id: String,
    #[allow(dead_code)]
    pub price_tier: Option<String>,
    pub checked_ids: Vec<u8>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MissingRequirement {
    pub code: &'static str,
    pub area: &'static str,
    pub consequence: &'static str,
}

#[derive(Debug, Serialize)]
pub struct PreflightResponse {
    pub readiness_status: &'static str,
    pub readiness_label: &'static str,
    pub score: usize,
    pub total: usize,
    pub selected_package: &'static str,
    pub selected_price: &'static str,
    pub tier_label: &'static str,
    pub summary: String,
    pub recommended_next_step: String,
    pub missing_items: Vec<MissingRequirement>,
    pub whatsapp_draft_text: String,
    pub whatsapp_url: Option<String>,
    pub mailto_url: String,
    pub instagram_url: String,
    pub is_placeholder_contact: bool,
}

pub fn evaluate_preflight(req: &PreflightRequest, data: &SiteData) -> PreflightResponse {
    let pkg = data
        .packages
        .iter()
        .find(|p| p.id == req.package_id)
        .unwrap_or(&data.packages[0]); // default: Market Research

    let mut missing_items = Vec::new();
    let mut score = 0usize;

    for item in &data.preflight_items {
        if req.checked_ids.contains(&item.id) {
            score += 1;
        } else {
            missing_items.push(MissingRequirement {
                code: item.code,
                area: item.area,
                consequence: item.consequence,
            });
        }
    }

    let total = data.preflight_items.len();
    let is_meta_ads = pkg.id == "meta-ads";

    let (readiness_status, readiness_label, summary, recommended_next_step) = if !is_meta_ads {
        let step_hint = match pkg.id {
            "market-research" => "Kirim draf ini beserta 1–2 nama kompetitor utama Anda agar kami bisa mengarahkan ruang lingkup (Ringan, Standar, atau Kompleks).",
            "content-planner" => "Kirim draf ini lewat email atau DM Instagram untuk menentukan jadwal Bi-Weekly (2 minggu) atau Bulanan, serta apakah perlu dipadukan dengan Paket Foto AI.",
            "aset-produk-ai" => "Sertakan 1–2 contoh foto produk asli saat menghubungi kami agar bisa kami cek kelayakannya sebelum pembayaran.",
            _ => "Kirim draf ini lewat email atau DM Instagram @narampaid untuk diskusi awal.",
        };
        (
            "siap_mulai",
            "Siap dimulai",
            format!(
                "{} ({}, {}) tidak mensyaratkan kelima poin Meta Ads untuk mulai. Estimasi pengerjaan: {}.",
                pkg.name, pkg.price_range, pkg.price_unit_note, pkg.sla_duration
            ),
            step_hint.to_string(),
        )
    } else if score == total {
        (
            "siap_launch",
            "Siap mulai Meta Ads (5/5 terpenuhi)",
            format!(
                "Kelima poin kesiapan untuk {} ({}) sudah terpenuhi. Anda bisa mulai lewat Trial Testing 14 Hari (Rp450.000) atau langsung bulanan.",
                pkg.name, pkg.price_unit_note
            ),
            "Kirim draf ini lewat email atau DM Instagram @narampaid. Jika sebelumnya sudah mengambil Market Research, biaya setup kampanye otomatis gratis.".to_string(),
        )
    } else if score >= 3 {
        (
            "perlu_persiapan",
            "Perlu beberapa persiapan dulu",
            format!(
                "Baru {}/{} poin yang siap untuk {}. Menyalakan iklan sebelum poin yang kurang beres berisiko membuat saldo iklan tidak terpakai maksimal.",
                score, total, pkg.name
            ),
            "Lengkapi poin yang belum dicentang dulu, atau mulai dari Trial 14 Hari sambil merapikan bahan. Klien Market Research mendapat gratis biaya setup saat lanjut ke Meta Ads.".to_string(),
        )
    } else {
        (
            "rekomendasi_pintu_masuk",
            "Sebaiknya mulai dari fondasi dulu",
            format!(
                "Baru {}/{} poin yang siap. Sebelum mengalokasikan saldo iklan Rp1,5–2 juta per bulan, lebih aman merapikan pesan dan visual produk terlebih dulu.",
                score, total
            ),
            "Pertimbangkan mulai dari Market Research (mulai Rp250.000), Content Planner (mulai Rp350.000 / 2 minggu), atau Aset Produk AI (mulai Rp150.000).".to_string(),
        )
    };

    let brand_clean = req
        .brand_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("[Nama Brand / UMKM]");

    let missing_summary = if missing_items.is_empty() {
        "Semua 5 poin kesiapan siap".to_string()
    } else {
        let areas: Vec<&str> = missing_items.iter().map(|m| m.area).collect();
        format!("Belum siap: {}", areas.join(", "))
    };

    let notes_line = req
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|n| format!("\nCatatan: {}", n))
        .unwrap_or_default();

    let whatsapp_draft_text = format!(
        "Halo Narampa, saya mau konsultasi.\nBrand/UMKM: {}\nLayanan: {}\nRentang harga: {} ({})\nKesiapan: {}/{} ({}){}",
        brand_clean,
        pkg.name,
        pkg.price_range,
        pkg.price_unit_note,
        score,
        total,
        missing_summary,
        notes_line
    );

    let whatsapp_url = if !data.contact.is_placeholder && !data.contact.whatsapp_number.is_empty() {
        let encoded = utf8_percent_encode(&whatsapp_draft_text, NON_ALPHANUMERIC).to_string();
        Some(format!(
            "https://wa.me/{}?text={}",
            data.contact.whatsapp_number, encoded
        ))
    } else {
        None
    };

    let subject = format!("Konsultasi {} — {}", pkg.name, brand_clean);
    let mailto_url = format!(
        "mailto:{}?subject={}&body={}",
        data.contact.email,
        utf8_percent_encode(&subject, NON_ALPHANUMERIC),
        utf8_percent_encode(&whatsapp_draft_text, NON_ALPHANUMERIC)
    );

    PreflightResponse {
        readiness_status,
        readiness_label,
        score,
        total,
        selected_package: pkg.name,
        selected_price: pkg.price_range,
        tier_label: pkg.category_tag,
        summary,
        recommended_next_step,
        missing_items,
        whatsapp_draft_text,
        whatsapp_url,
        mailto_url,
        instagram_url: data.contact.instagram_url.clone(),
        is_placeholder_contact: data.contact.is_placeholder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{ContactConfig, build_site_data};

    fn test_data() -> SiteData {
        build_site_data(ContactConfig {
            whatsapp_number: String::new(),
            whatsapp_display: "[NO_WA_NARAMPA]".to_string(),
            email: "sale@narampa.biz.id".to_string(),
            instagram: "@narampaid".to_string(),
            instagram_url: "https://www.instagram.com/narampaid/".to_string(),
            threads: "@narampaid".to_string(),
            threads_url: "https://www.threads.com/@narampaid".to_string(),
            tiktok: "@narampaid".to_string(),
            tiktok_url: "https://www.tiktok.com/@narampaid?lang=en".to_string(),
            is_placeholder: true,
        })
    }

    #[test]
    fn public_catalog_matches_md_and_hides_internal_terms() {
        let data = test_data();
        assert_eq!(data.packages.len(), 4);
        assert_eq!(data.packages[0].id, "market-research");
        assert_eq!(data.packages[0].price_range, "Rp250.000 – Rp750.000");
        assert_eq!(data.packages[1].id, "content-planner");
        assert_eq!(data.packages[1].price_range, "Rp350.000 – Rp650.000");
        assert_eq!(data.packages[2].id, "aset-produk-ai");
        assert_eq!(data.packages[2].price_range, "Rp150.000 – Rp300.000+");
        assert_eq!(data.packages[3].id, "meta-ads");
        assert_eq!(data.packages[3].price_range, "Rp450.000 – Rp1.500.000");

        let serialized = serde_json::to_string(&data).unwrap();
        for forbidden in [
            "Internal Tools",
            "Raw Quote Bank",
            "Dosa CS",
            "Content Bridge Prompt",
            "Master Tracker",
            "Zero-Meeting",
            "Ads-Ready Creative Pack",
        ] {
            assert!(
                !serialized.contains(forbidden),
                "Internal term `{forbidden}` must not appear in public data"
            );
        }
    }

    #[test]
    fn preflight_all_five_ready_for_meta_ads() {
        let data = test_data();
        let req = PreflightRequest {
            brand_name: Some("Kopi Sare".to_string()),
            package_id: "meta-ads".to_string(),
            price_tier: None,
            checked_ids: vec![1, 2, 3, 4, 5],
            notes: None,
        };
        let res = evaluate_preflight(&req, &data);
        assert_eq!(res.readiness_status, "siap_launch");
        assert_eq!(res.score, 5);
        assert!(res.missing_items.is_empty());
        assert!(res.mailto_url.starts_with("mailto:sale@narampa.biz.id"));
    }

    #[test]
    fn preflight_partial_flags_missing_items_for_meta_ads() {
        let data = test_data();
        let req = PreflightRequest {
            brand_name: Some("Batik Pamekasan".to_string()),
            package_id: "meta-ads".to_string(),
            price_tier: None,
            checked_ids: vec![1, 3, 4],
            notes: Some("Foto produk menyusul".to_string()),
        };
        let res = evaluate_preflight(&req, &data);
        assert_eq!(res.readiness_status, "perlu_persiapan");
        assert_eq!(res.score, 3);
        assert_eq!(res.missing_items.len(), 2);
        assert!(res.missing_items.iter().any(|m| m.code == "PF-02"));
    }

    #[test]
    fn preflight_non_ads_services_are_ready_to_start() {
        let data = test_data();
        let req = PreflightRequest {
            brand_name: None,
            package_id: "aset-produk-ai".to_string(),
            price_tier: None,
            checked_ids: vec![2],
            notes: None,
        };
        let res = evaluate_preflight(&req, &data);
        assert_eq!(res.readiness_status, "siap_mulai");
        assert!(res.recommended_next_step.contains("foto produk asli"));
    }
}
