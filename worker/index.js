import siteData from './site-data.json' with { type: 'json' };

const SECURITY_HEADERS = {
  'X-Content-Type-Options': 'nosniff',
  'Referrer-Policy': 'strict-origin-when-cross-origin',
  'X-Frame-Options': 'SAMEORIGIN',
};

function jsonResponse(body, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      'Content-Type': 'application/json; charset=utf-8',
      ...SECURITY_HEADERS,
    },
  });
}

function evaluatePreflight(req, data) {
  const pkg =
    data.packages.find((p) => p.id === req.package_id) || data.packages[0];
  const checkedSet = new Set(
    Array.isArray(req.checked_ids) ? req.checked_ids.map(Number) : []
  );

  const missingItems = [];
  let score = 0;

  for (const item of data.preflight_items) {
    if (checkedSet.has(item.id)) {
      score += 1;
    } else {
      missingItems.push({
        code: item.code,
        area: item.area,
        consequence: item.consequence,
      });
    }
  }

  const total = data.preflight_items.length;
  const isMetaAds = pkg.id === 'meta-ads';

  let readinessStatus;
  let readinessLabel;
  let summary;
  let recommendedNextStep;

  if (!isMetaAds) {
    const hints = {
      'market-research':
        'Kirim draf ini beserta 1–2 nama kompetitor utama Anda agar kami bisa mengarahkan ruang lingkup (Ringan, Standar, atau Kompleks).',
      'content-planner':
        'Kirim draf ini lewat email atau DM Instagram untuk menentukan jadwal Bi-Weekly (2 minggu) atau Bulanan, serta apakah perlu dipadukan dengan Paket Foto AI.',
      'aset-produk-ai':
        'Sertakan 1–2 contoh foto produk asli saat menghubungi kami agar bisa kami cek kelayakannya sebelum pembayaran.',
    };
    readinessStatus = 'siap_mulai';
    readinessLabel = 'Siap dimulai';
    summary = `${pkg.name} (${pkg.price_range}, ${pkg.price_unit_note}) tidak mensyaratkan kelima poin Meta Ads untuk mulai. Estimasi pengerjaan: ${pkg.sla_duration}.`;
    recommendedNextStep =
      hints[pkg.id] ||
      'Kirim draf ini lewat email atau DM Instagram @narampaid untuk diskusi awal.';
  } else if (score === total) {
    readinessStatus = 'siap_launch';
    readinessLabel = 'Siap mulai Meta Ads (5/5 terpenuhi)';
    summary = `Kelima poin kesiapan untuk ${pkg.name} (${pkg.price_unit_note}) sudah terpenuhi. Anda bisa mulai lewat Trial Testing 14 Hari (Rp450.000) atau langsung bulanan.`;
    recommendedNextStep =
      'Kirim draf ini lewat email atau DM Instagram @narampaid. Jika sebelumnya sudah mengambil Market Research, biaya setup kampanye otomatis gratis.';
  } else if (score >= 3) {
    readinessStatus = 'perlu_persiapan';
    readinessLabel = 'Perlu beberapa persiapan dulu';
    summary = `Baru ${score}/${total} poin yang siap untuk ${pkg.name}. Menyalakan iklan sebelum poin yang kurang beres berisiko membuat saldo iklan tidak terpakai maksimal.`;
    recommendedNextStep =
      'Lengkapi poin yang belum dicentang dulu, atau mulai dari Trial 14 Hari sambil merapikan bahan. Klien Market Research mendapat gratis biaya setup saat lanjut ke Meta Ads.';
  } else {
    readinessStatus = 'rekomendasi_pintu_masuk';
    readinessLabel = 'Sebaiknya mulai dari fondasi dulu';
    summary = `Baru ${score}/${total} poin yang siap. Sebelum mengalokasikan saldo iklan Rp1,5–2 juta per bulan, lebih aman merapikan pesan dan visual produk terlebih dulu.`;
    recommendedNextStep =
      'Pertimbangkan mulai dari Market Research (mulai Rp250.000), Content Planner (mulai Rp350.000 / 2 minggu), atau Aset Produk AI (mulai Rp150.000).';
  }

  const brandClean =
    typeof req.brand_name === 'string' && req.brand_name.trim().length > 0
      ? req.brand_name.trim()
      : '[Nama Brand / UMKM]';

  const missingSummary =
    missingItems.length === 0
      ? 'Semua 5 poin kesiapan siap'
      : `Belum siap: ${missingItems.map((m) => m.area).join(', ')}`;

  const notesLine =
    typeof req.notes === 'string' && req.notes.trim().length > 0
      ? `\nCatatan: ${req.notes.trim()}`
      : '';

  const draftText = `Halo Narampa, saya mau konsultasi.\nBrand/UMKM: ${brandClean}\nLayanan: ${pkg.name}\nRentang harga: ${pkg.price_range} (${pkg.price_unit_note})\nKesiapan: ${score}/${total} (${missingSummary})${notesLine}`;

  const whatsappUrl =
    !data.contact.is_placeholder && data.contact.whatsapp_number
      ? `https://wa.me/${data.contact.whatsapp_number}?text=${encodeURIComponent(draftText)}`
      : null;

  const subject = `Konsultasi ${pkg.name} — ${brandClean}`;
  const mailtoUrl = `mailto:${data.contact.email}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(draftText)}`;

  return {
    readiness_status: readinessStatus,
    readiness_label: readinessLabel,
    score,
    total,
    selected_package: pkg.name,
    selected_price: pkg.price_range,
    tier_label: pkg.category_tag,
    summary,
    recommended_next_step: recommendedNextStep,
    missing_items: missingItems,
    whatsapp_draft_text: draftText,
    whatsapp_url: whatsappUrl,
    mailto_url: mailtoUrl,
    instagram_url: data.contact.instagram_url,
    is_placeholder_contact: data.contact.is_placeholder,
  };
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const { pathname } = url;

    if (pathname === '/api/health' && request.method === 'GET') {
      return jsonResponse({
        status: 'ok',
        service: 'narampa-web',
        version: '0.1.0',
        engine: 'cloudflare-workers-edge',
      });
    }

    if (pathname === '/api/packages' && request.method === 'GET') {
      return jsonResponse(siteData.packages);
    }

    if (pathname === '/api/preflight' && request.method === 'POST') {
      let payload;
      try {
        payload = await request.json();
      } catch {
        return jsonResponse({ error: 'Payload JSON tidak valid.' }, 400);
      }
      if (!payload || typeof payload !== 'object' || typeof payload.package_id !== 'string') {
        return jsonResponse({ error: 'Field package_id wajib diisi.' }, 400);
      }

      const result = evaluatePreflight(payload, siteData);
      console.log(
        JSON.stringify({
          event: 'preflight_evaluated',
          package_id: payload.package_id,
          score: result.score,
          status: result.readiness_status,
        })
      );
      return jsonResponse(result);
    }

    if (pathname.startsWith('/api/')) {
      return jsonResponse({ error: 'Endpoint tidak ditemukan.' }, 404);
    }

    return env.ASSETS.fetch(request);
  },
};
