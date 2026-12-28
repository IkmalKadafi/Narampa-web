(() => {
  'use strict';

  document.documentElement.classList.add('js-ready');
  const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const isDarkHeroPage = document.body.classList.contains('page-dark-hero');

  // 1. Floating Island Header state via IntersectionObserver (no scroll listeners)
  const islandHeader = document.getElementById('islandHeader');
  const topSentinel = document.getElementById('topSentinel');
  let isAtTop = true;

  function syncHeaderMode() {
    if (!islandHeader) return;
    if (!isDarkHeroPage) {
      islandHeader.classList.remove('is-cinema-mode');
      islandHeader.classList.add('is-light-page');
      return;
    }
    if (isAtTop) {
      islandHeader.classList.add('is-cinema-mode');
      islandHeader.classList.remove('is-scrolled');
    } else {
      islandHeader.classList.remove('is-cinema-mode');
      islandHeader.classList.add('is-scrolled');
    }
  }

  if (topSentinel && 'IntersectionObserver' in window) {
    const topObserver = new IntersectionObserver(
      (entries) => {
        isAtTop = entries[0].isIntersecting;
        syncHeaderMode();
      },
      { threshold: 0.05 }
    );
    topObserver.observe(topSentinel);
  }
  syncHeaderMode();

  // 2. Full-screen staggered mobile overlay with Escape dismissal
  const navToggle = document.getElementById('navToggle');
  const mobileOverlay = document.getElementById('mobileOverlay');

  function setMenuOpen(open) {
    if (!navToggle || !mobileOverlay) return;
    navToggle.classList.toggle('is-open', open);
    navToggle.setAttribute('aria-expanded', String(open));
    navToggle.setAttribute('aria-label', open ? 'Tutup menu navigasi' : 'Buka menu navigasi');
    document.body.classList.toggle('menu-open', open);

    if (open) {
      mobileOverlay.hidden = false;
      requestAnimationFrame(() => mobileOverlay.classList.add('is-open'));
    } else {
      mobileOverlay.classList.remove('is-open');
      window.setTimeout(() => {
        if (!mobileOverlay.classList.contains('is-open')) mobileOverlay.hidden = true;
      }, 460);
    }
  }

  if (navToggle && mobileOverlay) {
    navToggle.addEventListener('click', () => setMenuOpen(!mobileOverlay.classList.contains('is-open')));
    mobileOverlay.querySelectorAll('a').forEach((link) => link.addEventListener('click', () => setMenuOpen(false)));
    document.addEventListener('keydown', (ev) => {
      if (ev.key === 'Escape' && mobileOverlay.classList.contains('is-open')) {
        setMenuOpen(false);
        navToggle.focus();
      }
    });
  }

  // 3. Home Full-Viewport Hero Choreography (3.2s clean intro -> blur bg + centered reveal)
  const heroStage = document.getElementById('heroStage');
  const heroFilm = document.getElementById('heroFilm');
  const heroProgressFill = document.getElementById('heroProgressFill');
  const REVEAL_DELAY_MS = 3200;
  let isHeroRevealed = false;
  let revealTimer = null;
  let fallbackTimer = null;

  function clearHeroTimers() {
    if (revealTimer) {
      window.clearTimeout(revealTimer);
      revealTimer = null;
    }
    if (fallbackTimer) {
      window.clearTimeout(fallbackTimer);
      fallbackTimer = null;
    }
  }

  function revealHero(opts = {}) {
    if (!heroStage) return;
    clearHeroTimers();
    if (isHeroRevealed && !opts.force) return;
    isHeroRevealed = true;
    heroStage.classList.add('is-revealed');
    if (heroProgressFill) heroProgressFill.style.transform = 'scaleX(1)';

    if (heroFilm && opts.pauseVideo) {
      heroFilm.pause();
    }
  }

  if (heroStage && heroFilm) {
    if (prefersReduced) {
      revealHero({ pauseVideo: true, force: true });
    } else {
      heroFilm.loop = true;
      heroFilm.play().catch(() => revealHero({ pauseVideo: true }));
      revealTimer = window.setTimeout(() => revealHero(), REVEAL_DELAY_MS);
      fallbackTimer = window.setTimeout(() => revealHero(), 4200);

      heroFilm.addEventListener('timeupdate', () => {
        if (!heroProgressFill || isHeroRevealed) return;
        const pct = Math.min(1, (heroFilm.currentTime * 1000) / REVEAL_DELAY_MS);
        heroProgressFill.style.transform = `scaleX(${pct.toFixed(3)})`;
      });

      heroFilm.addEventListener('error', () => revealHero({ pauseVideo: true }));

      heroStage.addEventListener('click', (ev) => {
        if (isHeroRevealed) return;
        if (ev.target.closest('a, button')) return;
        revealHero();
      });
    }
  }

  // 3b. Hero ambient soundscape (Web Audio API, user-initiated toggle)
  const heroAudioToggle = document.getElementById('heroAudioToggle');
  if (heroStage && heroAudioToggle) {
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    const audioLabel = heroAudioToggle.querySelector('.audio-toggle-label');
    let audioEngine = null;
    let isAudioActive = false;
    let isHeroVisible = true;
    let suspendTimer = null;

    const ACTIVE_GAIN = 0.15;
    const DUCKED_GAIN = 0.05;
    const MUTED_GAIN = 0.0001;

    function createHeroAmbiance() {
      const ctx = new AudioCtx();
      const master = ctx.createGain();
      master.gain.setValueAtTime(MUTED_GAIN, ctx.currentTime);
      master.connect(ctx.destination);

      // Warm low-pass filter for harmonic pad
      const padFilter = ctx.createBiquadFilter();
      padFilter.type = 'lowpass';
      padFilter.frequency.setValueAtTime(380, ctx.currentTime);
      padFilter.Q.setValueAtTime(0.6, ctx.currentTime);

      const padGain = ctx.createGain();
      padGain.gain.setValueAtTime(0.55, ctx.currentTime);
      padFilter.connect(padGain);
      padGain.connect(master);

      // Slow breathing LFO on pad filter
      const padLfo = ctx.createOscillator();
      const padLfoGain = ctx.createGain();
      padLfo.type = 'sine';
      padLfo.frequency.setValueAtTime(0.07, ctx.currentTime);
      padLfoGain.gain.setValueAtTime(120, ctx.currentTime);
      padLfo.connect(padLfoGain);
      padLfoGain.connect(padFilter.frequency);
      padLfo.start();

      // Grounding Dmaj9/Asus2 harmonic voices
      const voices = [
        { freq: 146.83, type: 'sine', detune: -3, gain: 0.34 },
        { freq: 220.0, type: 'triangle', detune: 2, gain: 0.22 },
        { freq: 293.66, type: 'sine', detune: -2, gain: 0.18 },
        { freq: 369.99, type: 'sine', detune: 3, gain: 0.12 },
      ];

      voices.forEach((v) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = v.type;
        osc.frequency.setValueAtTime(v.freq, ctx.currentTime);
        osc.detune.setValueAtTime(v.detune, ctx.currentTime);
        g.gain.setValueAtTime(v.gain, ctx.currentTime);
        osc.connect(g);
        g.connect(padFilter);
        osc.start();
      });

      // Subtle warm brown/pink noise breeze (4-second seamless loop)
      const bufferLen = ctx.sampleRate * 4;
      const noiseBuffer = ctx.createBuffer(1, bufferLen, ctx.sampleRate);
      const data = noiseBuffer.getChannelData(0);
      let lastOut = 0.0;
      for (let i = 0; i < bufferLen; i += 1) {
        const white = Math.random() * 2 - 1;
        data[i] = (lastOut + 0.04 * white) / 1.04;
        lastOut = data[i];
        data[i] *= 2.4;
      }

      const noiseSource = ctx.createBufferSource();
      noiseSource.buffer = noiseBuffer;
      noiseSource.loop = true;

      const breezeFilter = ctx.createBiquadFilter();
      breezeFilter.type = 'bandpass';
      breezeFilter.frequency.setValueAtTime(340, ctx.currentTime);
      breezeFilter.Q.setValueAtTime(0.7, ctx.currentTime);

      const breezeLfo = ctx.createOscillator();
      const breezeLfoGain = ctx.createGain();
      breezeLfo.type = 'sine';
      breezeLfo.frequency.setValueAtTime(0.09, ctx.currentTime);
      breezeLfoGain.gain.setValueAtTime(85, ctx.currentTime);
      breezeLfo.connect(breezeLfoGain);
      breezeLfoGain.connect(breezeFilter.frequency);
      breezeLfo.start();

      const breezeGain = ctx.createGain();
      breezeGain.gain.setValueAtTime(0.016, ctx.currentTime);

      noiseSource.connect(breezeFilter);
      breezeFilter.connect(breezeGain);
      breezeGain.connect(master);
      noiseSource.start();

      return { ctx, master };
    }

    function rampGain(target, durationSec) {
      if (!audioEngine) return;
      const { ctx, master } = audioEngine;
      const now = ctx.currentTime;
      master.gain.cancelScheduledValues(now);
      master.gain.setValueAtTime(Math.max(MUTED_GAIN, master.gain.value), now);
      master.gain.exponentialRampToValueAtTime(Math.max(MUTED_GAIN, target), now + durationSec);
    }

    function syncAudioToggleUi() {
      heroAudioToggle.classList.toggle('is-playing', isAudioActive);
      heroAudioToggle.setAttribute('aria-pressed', String(isAudioActive));
      heroAudioToggle.setAttribute(
        'aria-label',
        isAudioActive ? 'Matikan suara ambiance' : 'Aktifkan suara ambiance'
      );
      if (audioLabel) {
        audioLabel.textContent = isAudioActive ? 'Suara · Aktif' : 'Suara';
      }
    }

    if (!AudioCtx) {
      heroAudioToggle.hidden = true;
    } else {
      heroAudioToggle.addEventListener('click', () => {
        if (suspendTimer) {
          window.clearTimeout(suspendTimer);
          suspendTimer = null;
        }
        if (!isAudioActive) {
          if (!audioEngine) audioEngine = createHeroAmbiance();
          audioEngine.ctx.resume().catch(() => {});
          isAudioActive = true;
          rampGain(isHeroVisible ? ACTIVE_GAIN : DUCKED_GAIN, 1.2);
        } else {
          isAudioActive = false;
          rampGain(MUTED_GAIN, 0.6);
          suspendTimer = window.setTimeout(() => {
            if (!isAudioActive && audioEngine) {
              audioEngine.ctx.suspend().catch(() => {});
            }
          }, 680);
        }
        syncAudioToggleUi();
      });

      if ('IntersectionObserver' in window) {
        const audioStageObserver = new IntersectionObserver(
          (entries) => {
            isHeroVisible = entries[0].isIntersecting;
            if (isAudioActive && audioEngine && audioEngine.ctx.state === 'running') {
              rampGain(isHeroVisible ? ACTIVE_GAIN : DUCKED_GAIN, 0.8);
            }
          },
          { threshold: 0.15 }
        );
        audioStageObserver.observe(heroStage);
      }

      document.addEventListener('visibilitychange', () => {
        if (!audioEngine) return;
        if (document.hidden) {
          audioEngine.ctx.suspend().catch(() => {});
        } else if (isAudioActive) {
          audioEngine.ctx.resume().catch(() => {});
          rampGain(isHeroVisible ? ACTIVE_GAIN : DUCKED_GAIN, 0.8);
        }
      });
    }
  }

  // 4. Secondary video progress hairlines & lazy viewport playback
  const lazyVideos = document.querySelectorAll('video[data-lazy-play]');
  if (lazyVideos.length > 0 && !prefersReduced && 'IntersectionObserver' in window) {
    const videoObserver = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          const video = entry.target;
          if (entry.isIntersecting) {
            video.play().catch(() => {});
          } else {
            video.pause();
          }
        });
      },
      { threshold: 0.25 }
    );
    lazyVideos.forEach((v) => videoObserver.observe(v));
  }

  document.querySelectorAll('[data-progress-for]').forEach((fill) => {
    const id = fill.getAttribute('data-progress-for');
    const video = document.getElementById(id);
    if (!video) return;

    if (prefersReduced) {
      video.pause();
    }

    video.addEventListener('timeupdate', () => {
      if (!video.duration) return;
      fill.style.transform = `scaleX(${Math.min(1, video.currentTime / video.duration).toFixed(3)})`;
    });
  });

  // 5. Scroll reveal
  const reveals = document.querySelectorAll('.reveal');
  if (prefersReduced || !('IntersectionObserver' in window)) {
    reveals.forEach((el) => el.classList.add('is-visible'));
  } else {
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            io.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.08, rootMargin: '0px 0px -24px 0px' }
    );
    reveals.forEach((el) => io.observe(el));
  }

  // 6. Home Interactive Services Explorer (with keyboard arrow navigation)
  const explorerList = document.querySelector('.explorer-list');
  const explorerRows = Array.from(document.querySelectorAll('.explorer-row'));
  const explorerPanels = document.querySelectorAll('.explorer-panel');
  if (explorerRows.length > 0 && explorerPanels.length > 0) {
    const activateExplorerRow = (row) => {
      const targetId = row.getAttribute('data-explorer-target');
      explorerRows.forEach((r) => {
        const active = r === row;
        r.classList.toggle('is-active', active);
        r.setAttribute('aria-selected', String(active));
        r.setAttribute('tabindex', active ? '0' : '-1');
      });
      explorerPanels.forEach((p) => {
        p.classList.toggle('is-active', p.id === targetId);
      });
    };

    explorerRows.forEach((row) => {
      row.addEventListener('click', () => activateExplorerRow(row));
    });

    if (explorerList) {
      explorerList.addEventListener('keydown', (ev) => {
        const idx = explorerRows.indexOf(document.activeElement);
        if (idx === -1) return;
        let nextIdx = idx;
        if (ev.key === 'ArrowDown' || ev.key === 'ArrowRight') {
          nextIdx = (idx + 1) % explorerRows.length;
        } else if (ev.key === 'ArrowUp' || ev.key === 'ArrowLeft') {
          nextIdx = (idx - 1 + explorerRows.length) % explorerRows.length;
        } else {
          return;
        }
        ev.preventDefault();
        const nextRow = explorerRows[nextIdx];
        activateExplorerRow(nextRow);
        nextRow.focus();
      });
    }
  }

  // 7. Contact Page Pre-Flight Checklist -> POST /api/preflight
  const form = document.getElementById('preflightForm');
  const liveScore = document.getElementById('liveScore');
  const submitBtn = document.getElementById('submitPreflightBtn');
  const resultWrap = document.getElementById('preflightResult');
  const resultBadge = document.getElementById('resultBadge');
  const resultScore = document.getElementById('resultScore');
  const resultSummary = document.getElementById('resultSummary');
  const resultNext = document.getElementById('resultNext');
  const resultMissingWrap = document.getElementById('resultMissingWrap');
  const resultMissingList = document.getElementById('resultMissingList');
  const draftText = document.getElementById('draftText');
  const draftActions = document.getElementById('draftActions');
  const copyDraftBtn = document.getElementById('copyDraftBtn');
  const packageSelect = document.getElementById('packageSelect');

  if (packageSelect) {
    const requestedPkg = new URLSearchParams(window.location.search).get('paket');
    if (requestedPkg) {
      const match = Array.from(packageSelect.options).find((opt) => opt.value === requestedPkg);
      if (match) packageSelect.value = requestedPkg;
    }
  }

  function getCheckedIds() {
    if (!form) return [];
    return Array.from(form.querySelectorAll('input[name="checked_ids"]:checked')).map((el) => Number(el.value));
  }

  function updateScore() {
    if (liveScore) liveScore.textContent = String(getCheckedIds().length);
  }

  if (form) {
    form.querySelectorAll('input[name="checked_ids"]').forEach((cb) => cb.addEventListener('change', updateScore));
    updateScore();

    form.addEventListener('submit', async (ev) => {
      ev.preventDefault();
      if (!submitBtn || !resultWrap) return;

      const labelSpan = submitBtn.querySelector('span');
      const originalLabel = labelSpan ? labelSpan.textContent : '';
      submitBtn.disabled = true;
      if (labelSpan) labelSpan.textContent = 'Menyiapkan hasil...';

      const payload = {
        brand_name: document.getElementById('brandName')?.value.trim() || null,
        package_id: packageSelect?.value || 'market-research',
        checked_ids: getCheckedIds(),
        notes: document.getElementById('notesInput')?.value.trim() || null,
      };

      try {
        const res = await fetch('/api/preflight', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(payload),
        });
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        const data = await res.json();

        resultBadge.textContent = data.readiness_label;
        resultBadge.classList.toggle(
          'status-warn',
          data.readiness_status === 'perlu_persiapan' || data.readiness_status === 'rekomendasi_pintu_masuk'
        );
        resultScore.textContent = `${data.score}/${data.total}`;
        resultSummary.textContent = data.summary;
        resultNext.textContent = data.recommended_next_step;

        resultMissingList.innerHTML = '';
        const missingLabel = resultMissingWrap.querySelector('.pf-missing-label');
        if (missingLabel) {
          missingLabel.textContent =
            data.readiness_status === 'siap_mulai'
              ? 'Perlu disiapkan bila nanti lanjut ke Meta Ads'
              : 'Yang masih perlu disiapkan';
        }
        if (Array.isArray(data.missing_items) && data.missing_items.length > 0) {
          data.missing_items.forEach((m) => {
            const li = document.createElement('li');
            li.textContent = `${m.code} (${m.area}): ${m.consequence}`;
            resultMissingList.appendChild(li);
          });
          resultMissingWrap.hidden = false;
        } else {
          resultMissingWrap.hidden = true;
        }

        draftText.textContent = data.whatsapp_draft_text;
        draftActions.innerHTML = '';
        if (data.mailto_url) {
          const mailLink = document.createElement('a');
          mailLink.href = data.mailto_url;
          mailLink.className = 'btn-pill btn-pill-accent btn-pill-sm';

          const labelEl = document.createElement('span');
          labelEl.textContent = 'Kirim lewat Email';

          const iconWrap = document.createElement('span');
          iconWrap.className = 'btn-icon-circle';
          iconWrap.setAttribute('aria-hidden', 'true');
          iconWrap.innerHTML =
            '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 11.5L11.5 4.5M6 4.5h5.5V10"/></svg>';

          mailLink.appendChild(labelEl);
          mailLink.appendChild(iconWrap);
          draftActions.appendChild(mailLink);
        }
        if (data.instagram_url) {
          const igLink = document.createElement('a');
          igLink.href = data.instagram_url;
          igLink.target = '_blank';
          igLink.rel = 'noopener noreferrer';
          igLink.className = 'mini-pill-btn';
          igLink.textContent = 'DM Instagram';
          draftActions.appendChild(igLink);
        }

        resultWrap.hidden = false;
        resultWrap.scrollIntoView({ behavior: prefersReduced ? 'auto' : 'smooth', block: 'nearest' });
      } catch (err) {
        resultBadge.textContent = 'Gagal memuat hasil';
        resultBadge.classList.add('status-warn');
        resultScore.textContent = '-';
        resultSummary.textContent = 'Koneksi ke server terputus. Coba tekan tombol sekali lagi.';
        resultNext.textContent = String(err);
        resultMissingWrap.hidden = true;
        draftText.textContent = '';
        draftActions.innerHTML = '';
        resultWrap.hidden = false;
      } finally {
        submitBtn.disabled = false;
        if (labelSpan) labelSpan.textContent = originalLabel;
      }
    });
  }

  if (copyDraftBtn && draftText) {
    copyDraftBtn.addEventListener('click', async () => {
      const text = draftText.textContent || '';
      if (!text) return;
      try {
        await navigator.clipboard.writeText(text);
        copyDraftBtn.textContent = 'Tersalin';
        window.setTimeout(() => { copyDraftBtn.textContent = 'Salin draf'; }, 1800);
      } catch {
        copyDraftBtn.textContent = 'Pilih manual';
      }
    });
  }

  // 8. Portfolio Case-Study Editorial Carousel
  const carouselTrack = document.getElementById('caseCarouselTrack');
  if (carouselTrack) {
    const prevBtn = document.getElementById('caseCarouselPrev');
    const nextBtn = document.getElementById('caseCarouselNext');
    const counterEl = document.getElementById('caseCarouselCounter');
    const progressEl = document.getElementById('caseCarouselProgress');
    const filterBtns = document.querySelectorAll('[data-carousel-filter]');
    const slides = Array.from(carouselTrack.querySelectorAll('.case-slide-card'));
    let scrollRaf = null;

    function getVisibleSlides() {
      return slides.filter((s) => !s.hidden);
    }

    function getSlideStep() {
      const first = getVisibleSlides()[0];
      if (!first) return 320;
      const styles = window.getComputedStyle(carouselTrack);
      const gap = parseFloat(styles.columnGap || styles.gap || '24') || 24;
      return first.getBoundingClientRect().width + gap;
    }

    function pad2(n) {
      return String(n).padStart(2, '0');
    }

    function updateCarouselUi() {
      const visible = getVisibleSlides();
      const total = visible.length;
      const maxScroll = Math.max(0, carouselTrack.scrollWidth - carouselTrack.clientWidth);
      const currentScroll = carouselTrack.scrollLeft;

      if (prevBtn) prevBtn.disabled = currentScroll <= 4 || total === 0;
      if (nextBtn) nextBtn.disabled = maxScroll <= 4 || currentScroll >= maxScroll - 4;

      if (counterEl) {
        if (total === 0) {
          counterEl.textContent = '00 / 00';
        } else {
          const step = getSlideStep();
          const idx = Math.min(total, Math.max(1, Math.round(currentScroll / step) + 1));
          counterEl.textContent = `${pad2(idx)} / ${pad2(total)}`;
        }
      }

      if (progressEl) {
        if (total === 0) {
          progressEl.style.transform = 'scaleX(0)';
        } else if (maxScroll <= 4) {
          progressEl.style.transform = 'scaleX(1)';
        } else {
          const ratio = Math.min(1, Math.max(0.08, currentScroll / maxScroll));
          progressEl.style.transform = `scaleX(${ratio.toFixed(3)})`;
        }
      }
    }

    if (prevBtn) {
      prevBtn.addEventListener('click', () => {
        carouselTrack.scrollBy({
          left: -getSlideStep(),
          behavior: prefersReduced ? 'auto' : 'smooth',
        });
      });
    }

    if (nextBtn) {
      nextBtn.addEventListener('click', () => {
        carouselTrack.scrollBy({
          left: getSlideStep(),
          behavior: prefersReduced ? 'auto' : 'smooth',
        });
      });
    }

    filterBtns.forEach((btn) => {
      btn.addEventListener('click', () => {
        const filter = btn.getAttribute('data-carousel-filter') || 'all';
        filterBtns.forEach((b) => b.classList.toggle('is-active', b === btn));
        slides.forEach((slide) => {
          const cat = slide.getAttribute('data-category') || '';
          slide.hidden = filter !== 'all' && cat !== filter;
        });
        carouselTrack.scrollTo({ left: 0, behavior: 'auto' });
        updateCarouselUi();
      });
    });

    carouselTrack.addEventListener('scroll', () => {
      if (scrollRaf) return;
      scrollRaf = window.requestAnimationFrame(() => {
        scrollRaf = null;
        updateCarouselUi();
      });
    });

    carouselTrack.addEventListener('keydown', (ev) => {
      if (ev.key === 'ArrowRight') {
        ev.preventDefault();
        carouselTrack.scrollBy({ left: getSlideStep(), behavior: prefersReduced ? 'auto' : 'smooth' });
      } else if (ev.key === 'ArrowLeft') {
        ev.preventDefault();
        carouselTrack.scrollBy({ left: -getSlideStep(), behavior: prefersReduced ? 'auto' : 'smooth' });
      }
    });

    window.addEventListener('resize', updateCarouselUi);
    updateCarouselUi();
  }
})();
