mod api;
mod content;

use api::{PreflightRequest, PreflightResponse, evaluate_preflight};
use askama::Template;
use axum::{
    Json, Router,
    extract::{Query, Request as AxumRequest, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use content::{ContactConfig, SiteData, build_site_data};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    sync::Arc,
};
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    site_data: Arc<SiteData>,
}

#[derive(Debug, Default, Deserialize)]
struct ContactQuery {
    paket: Option<String>,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate<'a> {
    data: &'a SiteData,
    active_nav: &'static str,
    is_dark_hero: bool,
    canonical_path: &'static str,
}

#[derive(Template)]
#[template(path = "about.html")]
struct AboutTemplate<'a> {
    data: &'a SiteData,
    active_nav: &'static str,
    is_dark_hero: bool,
    canonical_path: &'static str,
}

#[derive(Template)]
#[template(path = "portfolio.html")]
struct PortfolioTemplate<'a> {
    data: &'a SiteData,
    active_nav: &'static str,
    is_dark_hero: bool,
    canonical_path: &'static str,
}

#[derive(Template)]
#[template(path = "services.html")]
struct ServicesTemplate<'a> {
    data: &'a SiteData,
    active_nav: &'static str,
    is_dark_hero: bool,
    canonical_path: &'static str,
}

#[derive(Template)]
#[template(path = "contact.html")]
struct ContactTemplate<'a> {
    data: &'a SiteData,
    active_nav: &'static str,
    is_dark_hero: bool,
    canonical_path: &'static str,
    selected_package_id: String,
}

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundTemplate<'a> {
    data: &'a SiteData,
    active_nav: &'static str,
    is_dark_hero: bool,
    canonical_path: &'static str,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    engine: &'static str,
}

fn render_template<T: Template>(tpl: T) -> Response {
    match tpl.render() {
        Ok(html) => (StatusCode::OK, Html(html)).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Template render error: {err}"),
        )
            .into_response(),
    }
}

async fn home_handler(State(state): State<AppState>) -> Response {
    render_template(HomeTemplate {
        data: &state.site_data,
        active_nav: "home",
        is_dark_hero: true,
        canonical_path: "/",
    })
}

async fn about_handler(State(state): State<AppState>) -> Response {
    render_template(AboutTemplate {
        data: &state.site_data,
        active_nav: "about",
        is_dark_hero: true,
        canonical_path: "/about",
    })
}

async fn portfolio_handler(State(state): State<AppState>) -> Response {
    render_template(PortfolioTemplate {
        data: &state.site_data,
        active_nav: "portfolio",
        is_dark_hero: true,
        canonical_path: "/portfolio",
    })
}

async fn services_handler(State(state): State<AppState>) -> Response {
    render_template(ServicesTemplate {
        data: &state.site_data,
        active_nav: "services",
        is_dark_hero: true,
        canonical_path: "/services",
    })
}

async fn contact_handler(
    State(state): State<AppState>,
    Query(query): Query<ContactQuery>,
) -> Response {
    let valid_id = query
        .paket
        .as_deref()
        .filter(|id| state.site_data.packages.iter().any(|p| p.id == *id))
        .unwrap_or("market-research")
        .to_string();

    render_template(ContactTemplate {
        data: &state.site_data,
        active_nav: "contact",
        is_dark_hero: true,
        canonical_path: "/contact",
        selected_package_id: valid_id,
    })
}

async fn not_found_handler(State(state): State<AppState>) -> Response {
    let tpl = NotFoundTemplate {
        data: &state.site_data,
        active_nav: "",
        is_dark_hero: false,
        canonical_path: "",
    };
    match tpl.render() {
        Ok(html) => (StatusCode::NOT_FOUND, Html(html)).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Template render error: {err}"),
        )
            .into_response(),
    }
}

async fn robots_handler(State(state): State<AppState>) -> Response {
    let body = format!(
        "User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n",
        state.site_data.site_url
    );
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        body,
    )
        .into_response()
}

async fn sitemap_handler(State(state): State<AppState>) -> Response {
    let base = &state.site_data.site_url;
    let body = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url><loc>{base}/</loc><priority>1.0</priority></url>
  <url><loc>{base}/about</loc><priority>0.8</priority></url>
  <url><loc>{base}/portfolio</loc><priority>0.8</priority></url>
  <url><loc>{base}/services</loc><priority>0.9</priority></url>
  <url><loc>{base}/contact</loc><priority>0.8</priority></url>
</urlset>
"#
    );
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        body,
    )
        .into_response()
}

async fn favicon_handler() -> Redirect {
    Redirect::permanent("/static/media/logo/narampa-logomark.png")
}

async fn security_and_cache_headers(req: AxumRequest, next: Next) -> Response {
    let is_static = req.uri().path().starts_with("/static/");
    let mut res = next.run(req).await;
    let is_ok = res.status().is_success();
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        HeaderValue::from_static("SAMEORIGIN"),
    );
    if is_static && is_ok {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=604800"),
        );
    }
    res
}

async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "narampa-web",
        version: env!("CARGO_PKG_VERSION"),
        engine: "rust-axum-ssr",
    })
}

async fn packages_handler(State(state): State<AppState>) -> Json<Vec<content::PackageItem>> {
    Json(state.site_data.packages.clone())
}

async fn preflight_handler(
    State(state): State<AppState>,
    Json(payload): Json<PreflightRequest>,
) -> Json<PreflightResponse> {
    Json(evaluate_preflight(&payload, &state.site_data))
}

fn build_router(state: AppState, static_dir: PathBuf) -> Router {
    Router::new()
        .route("/", get(home_handler))
        .route("/about", get(about_handler))
        .route("/portfolio", get(portfolio_handler))
        .route("/services", get(services_handler))
        .route("/contact", get(contact_handler))
        .route("/robots.txt", get(robots_handler))
        .route("/sitemap.xml", get(sitemap_handler))
        .route("/favicon.ico", get(favicon_handler))
        .route("/api/health", get(health_handler))
        .route("/api/packages", get(packages_handler))
        .route("/api/preflight", post(preflight_handler))
        .nest_service("/static", ServeDir::new(static_dir))
        .fallback(not_found_handler)
        .layer(middleware::from_fn(security_and_cache_headers))
        .with_state(state)
}

fn resolve_static_dir() -> PathBuf {
    if let Ok(dir) = env::var("STATIC_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    let local = PathBuf::from("static");
    if local.is_dir() {
        return local;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static")
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Gagal membuat folder {}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("Gagal menulis {}: {e}", path.display()))
}

fn export_static_site(
    site_data: &SiteData,
    dist_dir: &Path,
    worker_data_path: &Path,
) -> Result<(), String> {
    let home_html = HomeTemplate {
        data: site_data,
        active_nav: "home",
        is_dark_hero: true,
        canonical_path: "/",
    }
    .render()
    .map_err(|e| format!("Gagal render home.html: {e}"))?;

    let about_html = AboutTemplate {
        data: site_data,
        active_nav: "about",
        is_dark_hero: true,
        canonical_path: "/about",
    }
    .render()
    .map_err(|e| format!("Gagal render about.html: {e}"))?;

    let portfolio_html = PortfolioTemplate {
        data: site_data,
        active_nav: "portfolio",
        is_dark_hero: true,
        canonical_path: "/portfolio",
    }
    .render()
    .map_err(|e| format!("Gagal render portfolio.html: {e}"))?;

    let services_html = ServicesTemplate {
        data: site_data,
        active_nav: "services",
        is_dark_hero: true,
        canonical_path: "/services",
    }
    .render()
    .map_err(|e| format!("Gagal render services.html: {e}"))?;

    let contact_html = ContactTemplate {
        data: site_data,
        active_nav: "contact",
        is_dark_hero: true,
        canonical_path: "/contact",
        selected_package_id: "market-research".to_string(),
    }
    .render()
    .map_err(|e| format!("Gagal render contact.html: {e}"))?;

    let not_found_html = NotFoundTemplate {
        data: site_data,
        active_nav: "",
        is_dark_hero: false,
        canonical_path: "",
    }
    .render()
    .map_err(|e| format!("Gagal render not_found.html: {e}"))?;

    let base = &site_data.site_url;
    let robots_txt = format!("User-agent: *\nAllow: /\nSitemap: {base}/sitemap.xml\n");
    let sitemap_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url><loc>{base}/</loc><priority>1.0</priority></url>
  <url><loc>{base}/about</loc><priority>0.8</priority></url>
  <url><loc>{base}/portfolio</loc><priority>0.8</priority></url>
  <url><loc>{base}/services</loc><priority>0.9</priority></url>
  <url><loc>{base}/contact</loc><priority>0.8</priority></url>
</urlset>
"#
    );
    let headers_txt = "/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  X-Frame-Options: SAMEORIGIN\n\n/static/*\n  Cache-Control: public, max-age=604800\n";
    let redirects_txt = "/favicon.ico /static/media/logo/narampa-logomark.png 301\n";

    write_file(&dist_dir.join("index.html"), &home_html)?;
    write_file(&dist_dir.join("about/index.html"), &about_html)?;
    write_file(&dist_dir.join("portfolio/index.html"), &portfolio_html)?;
    write_file(&dist_dir.join("services/index.html"), &services_html)?;
    write_file(&dist_dir.join("contact/index.html"), &contact_html)?;
    write_file(&dist_dir.join("404.html"), &not_found_html)?;
    write_file(&dist_dir.join("robots.txt"), &robots_txt)?;
    write_file(&dist_dir.join("sitemap.xml"), &sitemap_xml)?;
    write_file(&dist_dir.join("_headers"), headers_txt)?;
    write_file(&dist_dir.join("_redirects"), redirects_txt)?;

    let json = serde_json::to_string_pretty(site_data)
        .map_err(|e| format!("Gagal serialisasi site-data.json: {e}"))?;
    write_file(worker_data_path, &format!("{json}\n"))?;
    Ok(())
}

#[tokio::main]
async fn main() {
    let contact = ContactConfig::from_env();
    let site_data = Arc::new(build_site_data(contact));

    if env::args().nth(1).as_deref() == Some("--export-static") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let dist_dir = root.join("dist");
        let worker_data_path = root.join("worker/site-data.json");
        export_static_site(&site_data, &dist_dir, &worker_data_path)
            .expect("Gagal mengekspor situs statis untuk Cloudflare");
        println!(
            "Ekspor statis selesai: {} & {}",
            dist_dir.display(),
            worker_data_path.display()
        );
        return;
    }

    let state = AppState { site_data };

    let static_dir = resolve_static_dir();
    let app = build_router(state, static_dir);

    let host: IpAddr = env::var("HOST")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from((host, port));

    println!("Narampa Web (Rust/Axum) berjalan di http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Gagal membuka port TCP untuk server Narampa");
    axum::serve(listener, app)
        .await
        .expect("Server HTTP Narampa berhenti tidak normal");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_app() -> Router {
        let contact = ContactConfig {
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
        };
        let state = AppState {
            site_data: Arc::new(build_site_data(contact)),
        };
        let static_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");
        build_router(state, static_dir)
    }

    async fn get_html(uri: &str) -> String {
        let res = test_app()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK, "route {uri} must return 200");
        let body = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(body.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn health_endpoint_returns_ok() {
        let text = get_html("/api/health").await;
        assert!(text.contains("\"status\":\"ok\""));
        assert!(text.contains("\"engine\":\"rust-axum-ssr\""));
    }

    #[tokio::test]
    async fn home_renders_updated_catalog_and_hero() {
        let html = get_html("/").await;
        assert!(html.contains("id=\"heroStage\""));
        assert!(html.contains("id=\"heroAudioToggle\""));
        assert!(html.contains("hero-scroll-cue"));
        assert!(html.contains("Tiga wujud hasil kerja sesuai layanan yang Anda pilih."));
        assert!(html.contains("exp-tier-list"));
        assert!(!html.contains("id=\"servicesPreviewFilm\""));
        assert!(html.contains("href=\"/static/media/logo/narampa-logomark.png\""));
        assert!(html.contains("Selaras kerjanya,"));
        assert!(html.contains("nyata hasilnya"));
        assert!(html.contains("aria-controls=\"panel-market-research\""));
        assert!(html.contains("Content Planner"));
        assert!(html.contains("Aset Produk AI"));
        assert!(html.contains("Pengelolaan Meta Ads"));
        assert!(html.contains("sale@narampa.biz.id"));
        assert!(html.contains("https://www.instagram.com/narampaid/"));
        assert!(html.contains("https://www.threads.com/@narampaid"));
        assert!(html.contains("https://www.tiktok.com/@narampaid?lang=en"));
        assert!(!html.contains("[NO_WA_NARAMPA]"));
        assert!(!html.contains("Internal Tools"));
        assert!(!html.contains("Ads-Ready Creative Pack"));
        assert!(html.contains("di atas satu pijakan data"));
        assert!(html.contains("Mari mulai dari satu obrolan singkat."));
        assert!(!html.contains("Rapikan dulu fondasinya"));
        assert!(!html.contains("belum ada studi kasus"));
        assert!(!html.contains("id=\"partnerStrip\""));
    }

    #[tokio::test]
    async fn about_renders_banyan_video_and_entropiata_illustration() {
        let html = get_html("/about").await;
        assert!(html.contains("/static/media/video/narampa-about-banyan.mp4"));
        assert!(html.contains("/static/media/logo/narampa-logomark.png"));
        assert!(html.contains("/static/media/illus/narampa-illus-entropiata.jpg"));
        assert!(html.contains("di atas satu pijakan data"));
        assert!(html.contains("hero-bottom-rail"));
        assert!(html.contains("Entropiata"));
    }

    #[tokio::test]
    async fn portfolio_renders_all_three_illustrations_and_service_links() {
        let html = get_html("/portfolio").await;
        assert!(html.contains("/static/media/illus/narampa-illus-research.jpg"));
        assert!(html.contains("/static/media/illus/narampa-illus-creative.jpg"));
        assert!(html.contains("/static/media/illus/narampa-illus-tracking.jpg"));
        assert!(html.contains("/services#layanan-market-research"));
        assert!(html.contains("/services#layanan-aset-produk-ai"));
        assert!(html.contains("/services#layanan-meta-ads"));
        assert!(html.contains("/static/media/hero/narampa-hero-portfolio.jpg"));
        assert!(html.contains("hero-bottom-rail"));
        assert!(html.contains("page-photo-hero"));
        assert!(!html.contains("belum ada studi kasus"));
        assert!(!html.contains("id=\"caseCarouselTrack\""));
        assert!(!html.contains("id=\"partnerStrip\""));
    }

    #[test]
    fn portfolio_renders_carousel_and_partners_when_populated() {
        let contact = ContactConfig {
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
        };
        let mut site_data = build_site_data(contact);
        site_data.case_studies = vec![
            content::CaseStudyItem {
                id: "case-01",
                code: "01",
                client_name: "Kopi Pesisir (Disamarkan)",
                industry: "F&B / Kopi",
                service_category: "meta-ads",
                service_label: "Meta Ads",
                year: "2026",
                image_path: "/static/media/illus/narampa-illus-tracking.jpg",
                image_alt: "Ilustrasi studi kasus 1",
                headline: "Uji pesan rasa dan harga untuk iklan Click-to-WA.",
                summary: "Ringkasan uji coba 14 hari.",
                metric_value: "Rp6.400 / chat",
                metric_label: "Biaya per chat rata-rata 14 hari",
                is_anonymized: true,
            },
            content::CaseStudyItem {
                id: "case-02",
                code: "02",
                client_name: "Tenun Barat",
                industry: "Fesyen",
                service_category: "aset-produk-ai",
                service_label: "Aset Produk AI",
                year: "2026",
                image_path: "/static/media/illus/narampa-illus-creative.jpg",
                image_alt: "Ilustrasi studi kasus 2",
                headline: "Variasi foto latar editorial tanpa studio ulang.",
                summary: "Enam visual katalog siap unggah.",
                metric_value: "6 aset",
                metric_label: "Siap pakai dalam 3 hari kerja",
                is_anonymized: false,
            },
            content::CaseStudyItem {
                id: "case-03",
                code: "03",
                client_name: "Skincare Alami A",
                industry: "Perawatan Diri",
                service_category: "market-research",
                service_label: "Market Research",
                year: "2026",
                image_path: "/static/media/illus/narampa-illus-research.jpg",
                image_alt: "Ilustrasi studi kasus 3",
                headline: "Pemetaan 5 kompetitor dan keluhan pembeli.",
                summary: "Menentukan 3 sudut pesan peluncuran.",
                metric_value: "5 kompetitor",
                metric_label: "Terpetakan dalam 2 hari kerja",
                is_anonymized: true,
            },
            content::CaseStudyItem {
                id: "case-04",
                code: "04",
                client_name: "Roastery Timur",
                industry: "F&B / Kopi",
                service_category: "content-planner",
                service_label: "Content Planner",
                year: "2026",
                image_path: "/static/media/illus/narampa-illus-creative.jpg",
                image_alt: "Ilustrasi studi kasus 4",
                headline: "Jadwal tayang 2 minggu berbasis ulasan pembeli.",
                summary: "Skrip video pendek siap rekam HP.",
                metric_value: "12 skrip",
                metric_label: "Terjadwal untuk 14 hari",
                is_anonymized: false,
            },
        ];
        site_data.partners = vec![
            content::PartnerItem {
                name: "Mitra Satu",
                sector: "Kuliner",
                logo_path: Some("/static/media/logo/narampa-wordmark.png"),
                url: Some("https://example.com"),
            },
            content::PartnerItem {
                name: "Mitra Dua",
                sector: "Fesyen",
                logo_path: None,
                url: None,
            },
        ];

        let portfolio_html = PortfolioTemplate {
            data: &site_data,
            active_nav: "portfolio",
            is_dark_hero: true,
            canonical_path: "/portfolio",
        }
        .render()
        .expect("portfolio template must render");

        assert!(portfolio_html.contains("id=\"caseCarouselTrack\""));
        assert!(portfolio_html.contains("id=\"caseCarouselPrev\""));
        assert!(portfolio_html.contains("id=\"caseCarouselNext\""));
        assert!(portfolio_html.contains("id=\"partnerStrip\""));
        assert!(portfolio_html.contains("Rp6.400 / chat"));
        assert!(portfolio_html.contains("Mitra Satu"));
        assert!(portfolio_html.contains("Mitra Dua"));

        let home_html = HomeTemplate {
            data: &site_data,
            active_nav: "home",
            is_dark_hero: true,
            canonical_path: "/",
        }
        .render()
        .expect("home template must render");

        assert!(home_html.contains("id=\"partnerStrip\""));
        assert!(home_html.contains("home-case-rail"));
        assert!(home_html.contains("Kopi Pesisir (Disamarkan)"));
    }

    #[tokio::test]
    async fn services_renders_four_services_without_internal_jargon() {
        let html = get_html("/services").await;
        for expected in [
            "id=\"layanan-market-research\"",
            "id=\"layanan-content-planner\"",
            "id=\"layanan-aset-produk-ai\"",
            "id=\"layanan-meta-ads\"",
            "Empat layanan saling terhubung.",
            "Kenali pasar usaha Anda, lalu jalankan promosi terukur",
            "page-video-hero",
            "hero-bottom-rail",
            "Rp250.000",
            "Rp350.000",
            "Rp150.000",
            "Rp450.000",
            "Rp750.000",
            "Rp1.250.000",
            "narampa-services-pottery.mp4",
            "narampa-hybrid-creative.mp4",
            "data-lazy-play",
        ] {
            assert!(html.contains(expected), "Missing `{expected}` on /services");
        }

        for forbidden in [
            "Internal Tools",
            "Raw Quote Bank",
            "Dosa CS",
            "Content Bridge Prompt",
            "Master Tracker",
            "Zero-Meeting",
            "Vitamin",
            "Painkiller",
            "Ads-Ready Creative Pack",
            "—dari",
        ] {
            assert!(!html.contains(forbidden), "Forbidden `{forbidden}` found on /services");
        }
    }

    #[tokio::test]
    async fn contact_prefills_selected_service_cleanly() {
        let html = get_html("/contact?paket=aset-produk-ai").await;
        assert!(html.contains("id=\"preflightForm\""));
        assert!(html.contains("/static/media/hero/narampa-hero-contact.jpg"));
        assert!(html.contains("hero-bottom-rail"));
        assert!(html.contains("page-photo-hero"));
        assert!(html.contains("value=\"aset-produk-ai\" selected"));
        assert!(html.contains("sale@narampa.biz.id"));
        assert!(html.contains("https://www.threads.com/@narampaid"));
        assert!(html.contains("Connect with Us!"));
        assert!(!html.contains("closing-ctas"));
        assert!(!html.contains("[NO_WA_NARAMPA]"));
        assert!(!html.contains("via Server Rust"));
    }

    #[tokio::test]
    async fn seo_routes_404_and_security_headers_work() {
        let app = test_app();

        let home_res = app
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(home_res.status(), StatusCode::OK);
        assert_eq!(
            home_res
                .headers()
                .get(header::X_CONTENT_TYPE_OPTIONS)
                .and_then(|v| v.to_str().ok()),
            Some("nosniff")
        );
        let home_body = String::from_utf8(
            home_res.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(home_body.contains("property=\"og:title\""));
        assert!(home_body.contains("rel=\"canonical\""));

        let robots = get_html("/robots.txt").await;
        assert!(robots.contains("Sitemap:"));

        let sitemap = get_html("/sitemap.xml").await;
        assert!(sitemap.contains("/services"));

        let fav_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/favicon.ico")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(fav_res.status().is_redirection());
        assert_eq!(
            fav_res
                .headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok()),
            Some("/static/media/logo/narampa-logomark.png")
        );

        let nf_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/halaman-tidak-ada")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(nf_res.status(), StatusCode::NOT_FOUND);
        let nf_body = String::from_utf8(
            nf_res.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(nf_body.contains("Halaman tidak ditemukan"));

        let css_res = app
            .oneshot(
                Request::builder()
                    .uri("/static/css/narampa.css")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(css_res.status(), StatusCode::OK);
        assert_eq!(
            css_res
                .headers()
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("public, max-age=604800")
        );
    }

    #[test]
    fn static_export_generates_all_pages_and_worker_data() {
        let contact = ContactConfig {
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
        };
        let site_data = build_site_data(contact);
        let temp_root = env::temp_dir().join("narampa_static_export_test");
        let _ = fs::remove_dir_all(&temp_root);
        let dist_dir = temp_root.join("dist");
        let worker_data = temp_root.join("worker/site-data.json");

        export_static_site(&site_data, &dist_dir, &worker_data)
            .expect("static export must succeed");

        for rel in [
            "index.html",
            "about/index.html",
            "portfolio/index.html",
            "services/index.html",
            "contact/index.html",
            "404.html",
            "robots.txt",
            "sitemap.xml",
            "_headers",
            "_redirects",
        ] {
            assert!(dist_dir.join(rel).is_file(), "Missing exported file `{rel}`");
        }
        assert!(worker_data.is_file(), "Missing worker/site-data.json");
        let json_text = fs::read_to_string(&worker_data).unwrap();
        assert!(json_text.contains("\"market-research\""));
        assert!(json_text.contains("\"threads_url\""));

        let _ = fs::remove_dir_all(&temp_root);
    }
}
