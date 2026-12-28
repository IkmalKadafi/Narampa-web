use serde::Serialize;
use std::env;

#[derive(Clone, Debug, Serialize)]
pub struct ContactConfig {
    pub whatsapp_number: String,
    pub whatsapp_display: String,
    pub email: String,
    pub instagram: String,
    pub instagram_url: String,
    pub threads: String,
    pub threads_url: String,
    pub tiktok: String,
    pub tiktok_url: String,
    pub is_placeholder: bool,
}

impl ContactConfig {
    pub fn from_env() -> Self {
        let wa_env = env::var("NARAMPA_WA_NUMBER").ok().filter(|v| !v.trim().is_empty());
        let email_env = env::var("NARAMPA_EMAIL").ok().filter(|v| !v.trim().is_empty());
        let ig_env = env::var("NARAMPA_IG_HANDLE").ok().filter(|v| !v.trim().is_empty());
        let ig_url_env = env::var("NARAMPA_IG_URL").ok().filter(|v| !v.trim().is_empty());
        let th_env = env::var("NARAMPA_THREADS_HANDLE").ok().filter(|v| !v.trim().is_empty());
        let th_url_env = env::var("NARAMPA_THREADS_URL").ok().filter(|v| !v.trim().is_empty());
        let tt_env = env::var("NARAMPA_TIKTOK_HANDLE").ok().filter(|v| !v.trim().is_empty());
        let tt_url_env = env::var("NARAMPA_TIKTOK_URL").ok().filter(|v| !v.trim().is_empty());

        let is_placeholder = wa_env.is_none();
        let whatsapp_number = wa_env.clone().unwrap_or_default();
        let whatsapp_display = wa_env.unwrap_or_else(|| "[NO_WA_NARAMPA]".to_string());
        let email = email_env.unwrap_or_else(|| "sale@narampa.biz.id".to_string());
        let instagram = ig_env.unwrap_or_else(|| "@narampaid".to_string());
        let instagram_url =
            ig_url_env.unwrap_or_else(|| "https://www.instagram.com/narampaid/".to_string());
        let threads = th_env.unwrap_or_else(|| "@narampaid".to_string());
        let threads_url =
            th_url_env.unwrap_or_else(|| "https://www.threads.com/@narampaid".to_string());
        let tiktok = tt_env.unwrap_or_else(|| "@narampaid".to_string());
        let tiktok_url =
            tt_url_env.unwrap_or_else(|| "https://www.tiktok.com/@narampaid?lang=en".to_string());

        Self {
            whatsapp_number,
            whatsapp_display,
            email,
            instagram,
            instagram_url,
            threads,
            threads_url,
            tiktok,
            tiktok_url,
            is_placeholder,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PillarItem {
    pub index: &'static str,
    pub name: &'static str,
    pub buyer: &'static str,
    pub deliverable: &'static str,
    pub scheme: &'static str,
    pub is_future: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct ServiceTier {
    pub name: &'static str,
    pub price: &'static str,
    pub scope: &'static str,
    pub handover: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct PackageItem {
    pub id: &'static str,
    pub number: &'static str,
    pub name: &'static str,
    pub category_tag: &'static str,
    pub is_monthly: bool,
    pub is_featured: bool,
    pub sla_duration: &'static str,
    pub price_range: &'static str,
    pub price_start: &'static str,
    pub price_unit_note: &'static str,
    pub headline_summary: &'static str,
    pub best_for: &'static str,
    pub consumer_note: &'static str,
    pub tiers: Vec<ServiceTier>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PortfolioBlueprint {
    pub index: &'static str,
    pub code: &'static str,
    pub status_label: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub image_path: &'static str,
    pub image_alt: &'static str,
    pub summary: &'static str,
    pub deliverables: Vec<&'static str>,
    pub timeline: &'static str,
    pub linked_package_id: &'static str,
    pub linked_package_label: &'static str,
    pub is_reversed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SlaStep {
    pub step_code: &'static str,
    pub window: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExclusionItem {
    pub title: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct PreflightItem {
    pub id: u8,
    pub code: &'static str,
    pub area: &'static str,
    pub requirement: &'static str,
    pub consequence: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct CaseStudyItem {
    pub id: &'static str,
    pub code: &'static str,
    pub client_name: &'static str,
    pub industry: &'static str,
    /// Salah satu: "market-research" | "content-planner" | "aset-produk-ai" | "meta-ads"
    pub service_category: &'static str,
    pub service_label: &'static str,
    pub year: &'static str,
    pub image_path: &'static str,
    pub image_alt: &'static str,
    pub headline: &'static str,
    pub summary: &'static str,
    /// Kosongkan ("") jika tidak ada metrik angka yang ditampilkan.
    pub metric_value: &'static str,
    pub metric_label: &'static str,
    pub is_anonymized: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct PartnerItem {
    pub name: &'static str,
    pub sector: &'static str,
    /// Jika Some("/static/media/partners/nama.png"), tampilkan logo monokrom.
    /// Jika None, tampilkan nama brand tipografis rapi.
    pub logo_path: Option<&'static str>,
    pub url: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SiteData {
    pub site_url: String,
    pub contact: ContactConfig,
    pub pillars: Vec<PillarItem>,
    pub portfolio_blueprints: Vec<PortfolioBlueprint>,
    pub case_studies: Vec<CaseStudyItem>,
    pub partners: Vec<PartnerItem>,
    pub packages: Vec<PackageItem>,
    pub sla_steps: Vec<SlaStep>,
    pub narampa_responsibilities: Vec<ExclusionItem>,
    pub client_responsibilities: Vec<ExclusionItem>,
    pub preflight_items: Vec<PreflightItem>,
}

/// Katalog layanan konsumen Narampa — disinkronkan dengan `katalog_skema_produk_narampa.md`.
/// Seluruh SOP internal, nama alat internal, dan layanan tertutup sengaja tidak disertakan.
pub fn build_site_data(contact: ContactConfig) -> SiteData {
    let site_url = env::var("SITE_URL")
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "https://narampa.biz.id".to_string());

    SiteData {
        site_url,
        contact,
        pillars: vec![
            PillarItem {
                index: "01",
                name: "Market Research",
                buyer: "UMKM berkembang dan calon pendiri brand",
                deliverable: "Ringkasan kompetitor, rentang harga pasar, pola keluhan pembeli, dan sudut pesan promosi siap pakai.",
                scheme: "Rp250.000 – Rp750.000 · sekali bayar",
                is_future: false,
            },
            PillarItem {
                index: "02",
                name: "Content Planner",
                buyer: "UMKM dengan tim foto/posting mandiri",
                deliverable: "Jadwal konten per 2 minggu atau bulanan lengkap dengan hook, draf teks atau skrip, dan arahan visual HP.",
                scheme: "Rp350.000 / 2 minggu atau Rp650.000 / bulan",
                is_future: false,
            },
            PillarItem {
                index: "03",
                name: "Aset Produk AI",
                buyer: "UMKM yang butuh variasi visual cepat",
                deliverable: "Foto produk atau klip pendek olahan AI berbasis foto asli Anda, siap dipakai untuk konten dan pengujian iklan.",
                scheme: "Rp150.000 – Rp300.000+ · per paket kuota",
                is_future: false,
            },
            PillarItem {
                index: "04",
                name: "Pengelolaan Meta Ads",
                buyer: "UMKM siap saldo iklan min. Rp1,5–2 juta/bln",
                deliverable: "Pemasangan dan pengelolaan iklan Click-to-WA/DM dengan pemantauan rutin dan laporan empat angka sederhana.",
                scheme: "Rp450.000 (trial 14 hari) · Rp750.000 – Rp1.500.000 / bulan",
                is_future: false,
            },
            PillarItem {
                index: "05",
                name: "Entropiata",
                buyer: "Berikutnya",
                deliverable: "Sedang kami siapkan di balik layar.",
                scheme: "Segera",
                is_future: true,
            },
        ],
        portfolio_blueprints: vec![
            PortfolioBlueprint {
                index: "01",
                code: "[01/03]",
                status_label: "Format kerja · sekali bayar",
                title: "Market Research",
                subtitle: "Pemetaan kompetitor, rentang harga, dan sudut pesan promosi siap pakai.",
                image_path: "/static/media/illus/narampa-illus-research.jpg",
                image_alt: "Ilustrasi editorial meja riset pasar Narampa dengan botol produk amber, buku catatan, kain hijau tua, dan jepitan terakota",
                summary: "Sebelum menambah stok atau biaya promosi, kami membaca cara kompetitor menjual, alasan pembeli memilih atau ragu, lalu menyusun sudut pesan yang bisa langsung Anda pakai.",
                deliverables: vec![
                    "Ringkasan 3–5 kompetitor dan rentang harga pasar",
                    "Pantauan iklan dan ulasan pembeli (tier Standar dan Kompleks)",
                    "3–5 sudut pesan promosi siap pakai",
                    "Laporan rapi PDF/slide lengkap dengan panduan audio singkat",
                ],
                timeline: "2–3 hari kerja",
                linked_package_id: "market-research",
                linked_package_label: "Lihat layanan Market Research",
                is_reversed: false,
            },
            PortfolioBlueprint {
                index: "02",
                code: "[02/03]",
                status_label: "Format kerja · per paket kuota",
                title: "Aset Produk AI (Gambar & Video)",
                subtitle: "Dari satu foto produk bersih menjadi beberapa variasi suasana latar siap unggah.",
                image_path: "/static/media/illus/narampa-illus-creative.jpg",
                image_alt: "Foto editorial produk kopi kemasan kraft dan cangkir keramik di atas batu travertine dengan cahaya pagi natural",
                summary: "Cocok saat Anda perlu variasi visual untuk konten media sosial atau pengujian materi iklan tanpa sesi studio ulang. Bentuk asli kemasan dan proporsi produk tetap dijaga.",
                deliverables: vec![
                    "4–6 foto produk olahan AI dalam maksimal 2 konsep suasana (rasio 1:1 atau 4:5)",
                    "Opsi 1–2 klip pendek gerak halus berdurasi 5–8 detik (rasio 9:16)",
                    "Persetujuan 1 foto contoh dulu sebelum sisa aset diproduksi",
                    "File dikirim via Google Drive tanpa watermark",
                ],
                timeline: "2–3 hari kerja",
                linked_package_id: "aset-produk-ai",
                linked_package_label: "Lihat layanan Aset Produk AI",
                is_reversed: true,
            },
            PortfolioBlueprint {
                index: "03",
                code: "[03/03]",
                status_label: "Format kerja · trial 14 hari / bulanan",
                title: "Pengelolaan Meta Ads & Laporan Ringkas",
                subtitle: "Memantau uang iklan terpakai, klik, chat masuk, dan catatan penjualan.",
                image_path: "/static/media/illus/narampa-illus-tracking.jpg",
                image_alt: "Foto editorial meja kerja analitik tenang dengan laptop, buku catatan kraft, dan cangkir keramik di cahaya pagi",
                summary: "Anda bisa memulai lewat uji coba 14 hari untuk melihat biaya per chat terlebih dulu sebelum berkomitmen bulanan. Laporan disusun memakai empat angka yang mudah dibaca pemilik usaha.",
                deliverables: vec![
                    "Pemasangan kampanye Click-to-WA/DM berbasis sudut pesan yang sudah dipilih",
                    "Pengecekan dan penyesuaian anggaran rutin 2x seminggu",
                    "Laporan ringkas berisi uang iklan terpakai, klik, chat masuk (biaya/chat), dan transaksi",
                    "Gratis biaya setup jika sebelumnya mengambil Market Research",
                ],
                timeline: "Setup 2–3 hari kerja",
                linked_package_id: "meta-ads",
                linked_package_label: "Lihat layanan Meta Ads",
                is_reversed: false,
            },
        ],
        // Wadah studi kasus klien (otomatis tersembunyi di / dan /portfolio selama kosong).
        // Contoh saat menambah studi kasus nyata (taruh gambar di static/media/portfolio/):
        // CaseStudyItem {
        //     id: "kopi-nusantara-01",
        //     code: "01",
        //     client_name: "Brand Kopi Lokal (Disamarkan)",
        //     industry: "F&B / Kopi",
        //     service_category: "meta-ads",
        //     service_label: "Meta Ads",
        //     year: "2026",
        //     image_path: "/static/media/portfolio/kopi-01.jpg",
        //     image_alt: "Visual kampanye produk kopi lokal",
        //     headline: "Menurunkan biaya per chat WA lewat sudut pesan rasa & harga.",
        //     summary: "Ringkasan singkat konteks masalah, langkah yang dikerjakan, dan hasil terukur.",
        //     metric_value: "Rp6.400 / chat",
        //     metric_label: "Biaya per chat rata-rata 14 hari",
        //     is_anonymized: true,
        // },
        case_studies: vec![],
        // Wadah logo mitra/klien (otomatis tersembunyi di / dan /portfolio selama kosong).
        // Contoh saat menambah mitra (taruh logo transparan di static/media/partners/):
        // PartnerItem {
        //     name: "Nama Brand",
        //     sector: "Kuliner",
        //     logo_path: Some("/static/media/partners/nama-brand.png"),
        //     url: Some("https://contoh.id"),
        // },
        partners: vec![],
        packages: vec![
            PackageItem {
                id: "market-research",
                number: "01",
                name: "Market Research",
                category_tag: "Sekali bayar",
                is_monthly: false,
                is_featured: true,
                sla_duration: "2–3 hari kerja",
                price_range: "Rp250.000 – Rp750.000",
                price_start: "Rp250.000",
                price_unit_note: "sekali bayar sesuai cakupan",
                headline_summary: "Membaca kompetitor, harga pasar, dan kebiasaan pembeli sebelum Anda mengambil keputusan promosi.",
                best_for: "UMKM yang penjualannya mulai datar, atau brand baru yang ingin menguji arah pasar sebelum meluncur.",
                consumer_note: "Siapkan 1 sampai 2 nama kompetitor di awal agar riset lebih terarah. Hasil riset menjadi bahan pertimbangan strategi, bukan pengganti perbaikan produk atau layanan toko.",
                tiers: vec![
                    ServiceTier {
                        name: "Ringan",
                        price: "Rp250.000",
                        scope: "1 produk utama, 3 kompetitor dari data publik, rentang harga pasar, dan 3 sudut pesan promosi.",
                        handover: "Dokumen 1–2 halaman (PDF atau Notion) dan penjelasan audio 2–3 menit.",
                    },
                    ServiceTier {
                        name: "Standar",
                        price: "Rp450.000 – Rp500.000",
                        scope: "1–2 kategori produk, 4–5 kompetitor, pantauan Meta Ad Library, rangkuman ulasan pembeli, dan 5 sudut pesan promosi.",
                        handover: "Dokumen 4–5 slide, ringkasan lewat chat, dan penjelasan audio 3–5 menit.",
                    },
                    ServiceTier {
                        name: "Kompleks",
                        price: "Rp750.000",
                        scope: "Multi produk, 5 kompetitor (opsi cek alur chat maks. 3 kompetitor), peta posisi pasar, dan ide bundel produk.",
                        handover: "Dokumen 6–8 slide dan 1 sesi diskusi 20–30 menit.",
                    },
                ],
            },
            PackageItem {
                id: "content-planner",
                number: "02",
                name: "Content Planner",
                category_tag: "2 mingguan / bulanan",
                is_monthly: true,
                is_featured: false,
                sla_duration: "Dikirim per gelombang 2 minggu",
                price_range: "Rp350.000 – Rp650.000",
                price_start: "Rp350.000",
                price_unit_note: "per 2 minggu atau per bulan",
                headline_summary: "Jadwal tayang dan draf konten agar akun usaha tetap aktif dengan pesan yang konsisten.",
                best_for: "UMKM yang sudah punya staf untuk mengambil foto atau video HP dan mengunggah konten, tetapi butuh arahan materi.",
                consumer_note: "Bisa dipadukan dengan Aset Produk AI bila tim Anda belum sempat memotret produk sendiri.",
                tiers: vec![
                    ServiceTier {
                        name: "Bi-Weekly (2 Minggu)",
                        price: "Rp350.000 / 2 minggu",
                        scope: "8 slot konten (masalah pembeli, bukti produk, dan penawaran) lengkap dengan hook, draf teks atau skrip, dan contoh referensi foto HP.",
                        handover: "Papan jadwal Notion atau Sheets, penjelasan audio 3–5 menit, dan maks. 1x revisi minor per gelombang.",
                    },
                    ServiceTier {
                        name: "Bulanan (Reguler)",
                        price: "Rp650.000 / bulan",
                        scope: "16–20 slot konten dikirim dalam 2 gelombang, dilengkapi 1x evaluasi ringan di akhir bulan.",
                        handover: "Papan jadwal Notion atau Sheets, penjelasan audio, dan maks. 1x revisi minor per gelombang.",
                    },
                ],
            },
            PackageItem {
                id: "aset-produk-ai",
                number: "03",
                name: "Aset Produk AI",
                category_tag: "Per paket kuota",
                is_monthly: false,
                is_featured: false,
                sla_duration: "2–3 hari kerja",
                price_range: "Rp150.000 – Rp300.000+",
                price_start: "Rp150.000",
                price_unit_note: "per paket kuota aset",
                headline_summary: "Mengolah foto produk asli Anda menjadi beberapa variasi suasana latar untuk konten dan iklan.",
                best_for: "UMKM yang butuh variasi visual lebih cepat tanpa sesi foto studio berulang.",
                consumer_note: "Kirim 1 sampai 2 foto produk asli sebelum pembayaran untuk pengecekan kualitas. Cocok untuk variasi suasana latar, bukan foto detail mikro seperti jahitan atau label sangat kecil.",
                tiers: vec![
                    ServiceTier {
                        name: "Paket Foto (Variasi Latar)",
                        price: "Rp150.000 – Rp250.000 / paket",
                        scope: "4–6 foto produk dalam maks. 2 konsep suasana, rasio 1:1 atau 4:5.",
                        handover: "Persetujuan 1 foto contoh dulu, revisi minor di tahap contoh, file dikirim lewat Google Drive tanpa watermark.",
                    },
                    ServiceTier {
                        name: "Paket Video Pendek (AI Motion)",
                        price: "Rp300.000+ / paket",
                        scope: "1–2 klip pendek 5–8 detik (rasio 9:16) dengan gerak kamera halus tanpa dialog kompleks.",
                        handover: "Maks. 1x revisi minor di luar ganti konsep atau produk, dikirim lewat Google Drive tanpa watermark.",
                    },
                    ServiceTier {
                        name: "Bundle Eksekusi",
                        price: "Lebih hemat dari eceran",
                        scope: "1 gelombang Content Planner dipadukan dengan 4–6 foto AI yang langsung disesuaikan ke tiap slot konten.",
                        handover: "Termasuk persetujuan 1 foto contoh dan maks. 1x revisi minor teks.",
                    },
                ],
            },
            PackageItem {
                id: "meta-ads",
                number: "04",
                name: "Pengelolaan Meta Ads",
                category_tag: "Trial 14 hari / bulanan",
                is_monthly: true,
                is_featured: false,
                sla_duration: "Setup 2–3 hari kerja",
                price_range: "Rp450.000 – Rp1.500.000",
                price_start: "Rp450.000",
                price_unit_note: "di luar saldo iklan ke Meta",
                headline_summary: "Pemasangan dan pengelolaan iklan Click-to-WA atau DM dengan pemantauan rutin setiap minggu.",
                best_for: "UMKM dengan admin chat aktif di jam kerja dan alokasi saldo iklan tersendiri langsung ke Meta.",
                consumer_note: "Narampa fokus mengelola biaya klik dan biaya chat masuk. Kecepatan balas chat dan proses closing tetap berada di tim Anda.",
                tiers: vec![
                    ServiceTier {
                        name: "Trial Testing (14 Hari)",
                        price: "Rp450.000 / 14 hari",
                        scope: "Khusus klien baru: 1 kampanye Click-to-WA atau DM, 2 kelompok audiens, dan 3 variasi materi untuk melihat biaya per chat sebelum lanjut bulanan.",
                        handover: "Laporan hari ke-14 (PDF atau tabel) dan penjelasan audio 3 menit.",
                    },
                    ServiceTier {
                        name: "Starter (Bulanan)",
                        price: "Rp750.000 / bulan",
                        scope: "1 kampanye utama, maks. 2 kelompok audiens, 3–4 variasi materi, dan pengecekan rutin 2x seminggu.",
                        handover: "Laporan akhir bulan dan penjelasan audio 5 menit.",
                    },
                    ServiceTier {
                        name: "Growth (Bulanan)",
                        price: "Rp1.250.000 – Rp1.500.000 / bulan",
                        scope: "1–2 kampanye (uji materi dan retargeting), pembaruan materi tiap 2 minggu, dan penyesuaian audiens berkala.",
                        handover: "Laporan bulanan, 1 sesi diskusi 20 menit, dan saran penyesuaian penawaran.",
                    },
                ],
            },
        ],
        sla_steps: vec![
            SlaStep {
                step_code: "01",
                window: "Awal proyek",
                title: "Brief dan cek bahan",
                detail: "Anda mengisi data produk beserta bahan awal (nama kompetitor atau foto produk asli) sebelum pengerjaan dimulai.",
            },
            SlaStep {
                step_code: "02",
                window: "Hari 1–2",
                title: "Pengerjaan awal",
                detail: "Tim mulai memetakan data pasar, menyusun slot konten, atau menyiapkan contoh visual pertama untuk persetujuan Anda.",
            },
            SlaStep {
                step_code: "03",
                window: "Hari 2–3",
                title: "Finalisasi dan pemasangan",
                detail: "Dokumen riset, papan jadwal, aset Google Drive, atau kampanye iklan dirampungkan dan diserahkan.",
            },
            SlaStep {
                step_code: "04",
                window: "Akhir periode",
                title: "Laporan dan evaluasi",
                detail: "Anda menerima ringkasan hasil beserta penjelasan audio singkat sebagai dasar langkah berikutnya.",
            },
        ],
        narampa_responsibilities: vec![
            ExclusionItem {
                title: "Riset dan materi",
                detail: "Menyusun dokumen riset, jadwal konten, atau aset visual sesuai cakupan paket yang dipilih.",
            },
            ExclusionItem {
                title: "Keaslian kemasan",
                detail: "Menjaga bentuk dan proporsi asli produk pada setiap olahan Aset Produk AI.",
            },
            ExclusionItem {
                title: "Pemantauan iklan",
                detail: "Mengecek biaya klik dan biaya chat 2x seminggu serta menghentikan materi yang terlalu mahal.",
            },
            ExclusionItem {
                title: "Pelaporan terbuka",
                detail: "Menyampaikan angka performa apa adanya tanpa istilah teknis yang membingungkan.",
            },
        ],
        client_responsibilities: vec![
            ExclusionItem {
                title: "Saldo iklan Meta",
                detail: "Minimal Rp1,5–2 juta per bulan untuk layanan Meta Ads, dibayar langsung melalui akun iklan Anda.",
            },
            ExclusionItem {
                title: "Foto produk asli",
                detail: "Mengirim foto produk yang terang dan fokus agar hasil olahan visual tetap natural.",
            },
            ExclusionItem {
                title: "Layanan chat dan penjualan",
                detail: "Admin aktif membalas pesan WA atau DM selama jam operasional toko.",
            },
            ExclusionItem {
                title: "Rekap angka transaksi",
                detail: "Mengirim 1 angka total transaksi dari iklan di akhir periode. Narampa tidak memberikan garansi omzet pasti.",
            },
        ],
        preflight_items: vec![
            PreflightItem {
                id: 1,
                code: "PF-01",
                area: "Produk, stok, dan margin",
                requirement: "Stok aman untuk memenuhi pesanan, harga jual dan promo sudah final, dan margin cukup menyerap biaya promosi.",
                consequence: "Sebaiknya rapikan penawaran dan stok dulu sebelum iklan dinyalakan.",
            },
            PreflightItem {
                id: 2,
                code: "PF-02",
                area: "Foto dan materi produk",
                requirement: "Tersedia 1–2 foto produk asli yang terang dan tidak buram untuk kebutuhan konten, iklan, atau olahan Aset Produk AI.",
                consequence: "Bila foto belum layak, kami kirim panduan foto HP sederhana dulu sebelum produksi.",
            },
            PreflightItem {
                id: 3,
                code: "PF-03",
                area: "Akses dan saldo iklan",
                requirement: "Akun iklan aktif dan metode pembayaran siap dengan saldo minimal Rp1,5–2 juta per bulan langsung ke Meta.",
                consequence: "Untuk anggaran di bawah itu, lebih aman mulai dari Content Planner dan Aset Produk AI dulu.",
            },
            PreflightItem {
                id: 4,
                code: "PF-04",
                area: "Admin atau CS aktif",
                requirement: "Ada admin yang siap membalas chat WA atau DM pembeli selama jam operasional toko.",
                consequence: "Tanpa CS aktif, iklan berisiko mendatangkan pesan masuk yang tidak terlayani.",
            },
            PreflightItem {
                id: 5,
                code: "PF-05",
                area: "Rekap transaksi akhir periode",
                requirement: "Bersedia mengirim 1 angka total transaksi yang berasal dari iklan di akhir periode laporan.",
                consequence: "Tanpa angka ini, laporan hanya mencakup klik dan jumlah chat masuk dari Meta.",
            },
        ],
    }
}
