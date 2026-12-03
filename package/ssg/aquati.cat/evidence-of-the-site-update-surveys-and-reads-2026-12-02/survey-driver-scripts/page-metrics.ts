(async () => {
  const DEEP = /*__DEEP__*/false;
  try {
    await document.fonts.ready;
  } catch {
    // Font loading rejected; measurements below record the failure.
  }
  await new Promise((r) => setTimeout(r, 150));
  const vw = window.innerWidth;
  const se = document.scrollingElement;
  const out = {
    path: location.pathname,
    vw,
    scheme: matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light',
    title: document.title,
    lang: document.documentElement.lang,
    scrollWidth: se ? se.scrollWidth : -1,
    overflowPx: se ? se.scrollWidth - vw : -1,
    viewportWidth: vw,
  };

  const lim = (arr, n) => arr.slice(0, n);

  const desc = (el) => ({
    tag: el.tagName.toLowerCase(),
    cls: typeof el.className === 'string' ? el.className.slice(0, 80) : '',
    text: (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 60),
  });

  // Elements whose box runs past the viewport horizontally.
  if (out.overflowPx > 0) {
    const off = [];
    for (const el of document.querySelectorAll('body *')) {
      const r = el.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) continue;
      if (r.right > vw + 1 || r.left < -1) {
        off.push({ ...desc(el), left: Math.round(r.left), right: Math.round(r.right) });
      }
    }
    out.overflowOffenders = lim(off, 12);
    out.overflowOffenderCount = off.length;
  }

  // Images: alt attribute presence, empty alt, broken source, rendered box.
  const imgs = [...document.images].map((img) => {
    const r = img.getBoundingClientRect();
    return {
      src: (img.currentSrc || img.src || '').replace(location.origin, ''),
      alt: img.getAttribute('alt'),
      nat: [img.naturalWidth, img.naturalHeight],
      complete: img.complete,
      loading: img.getAttribute('loading'),
      box: [Math.round(r.width), Math.round(r.height)],
    };
  });
  out.images = imgs;
  out.imagesMissingAlt = imgs.filter((i) => i.alt === null).map((i) => i.src);
  out.imagesEmptyAlt = imgs.filter((i) => i.alt === '').map((i) => i.src);
  out.imagesBroken = imgs.filter((i) => i.complete && (i.nat[0] === 0 || i.box[0] === 0 || i.box[1] === 0)).map((i) => i.src);
  out.imagesNotComplete = imgs.filter((i) => !i.complete).map((i) => i.src);

  // Stylesheets and scripts that the page actually references.
  out.stylesheets = [...document.styleSheets].map((s) => ({
    href: (s.href || '').replace(location.origin, ''),
  }));
  out.scripts = [...document.scripts].map((s) => s.src).filter(Boolean).map((s) => s.replace(location.origin, ''));
  out.preloads = [...document.querySelectorAll('link[rel="preload"]')].map((l) => l.getAttribute('href'));

  // Every URL the page asked for, from resource timing (status included).
  out.resources = performance.getEntriesByType('resource').map((e) => ({
    name: e.name.replace(location.origin, ''),
    status: e.responseStatus,
  }));

  // Loaded font faces.
  out.fonts = [...document.fonts].map((f) => ({ family: f.family, weight: f.weight, style: f.style, status: f.status }));
  out.fontsStatus = document.fonts.status;

  // Text hidden by its own box.
  const clipped = [];
  for (const el of document.querySelectorAll('body *')) {
    const cs = getComputedStyle(el);
    const hides = cs.overflowX === 'hidden' || cs.overflowY === 'hidden' || cs.overflowX === 'clip' || cs.textOverflow === 'ellipsis';
    if (!hides) continue;
    const dw = el.scrollWidth - el.clientWidth;
    const dh = el.scrollHeight - el.clientHeight;
    if (dw > 2 || dh > 2) {
      clipped.push({ ...desc(el), dw, dh, cw: el.clientWidth, sw: el.scrollWidth, ch: el.clientHeight, sh: el.scrollHeight });
    }
  }
  out.clipped = lim(clipped, 12);
  out.clippedCount = clipped.length;

  // Text painted outside its parent box.
  const escaped = [];
  for (const el of document.querySelectorAll('h1,h2,h3,h4,p,li,time,button,summary,code,span')) {
    const parent = el.parentElement;
    if (!parent) continue;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) continue;
    if (!(el.textContent || '').trim()) continue;
    const pr = parent.getBoundingClientRect();
    const overRight = Math.round(r.right - pr.right);
    const overLeft = Math.round(pr.left - r.left);
    const overBottom = Math.round(r.bottom - pr.bottom);
    if (overRight > 4 || overLeft > 4 || overBottom > 4) {
      escaped.push({ ...desc(el), overRight, overLeft, overBottom });
    }
  }
  out.escaped = lim(escaped, 12);
  out.escapedCount = escaped.length;

  // Block elements whose painted boxes overlap, excluding ancestor pairs.
  const blocks = [];
  for (const el of document.querySelectorAll('h1,h2,h3,h4,p,li,time,button,summary')) {
    const r = el.getBoundingClientRect();
    if (r.width < 40 || r.height < 8) continue;
    if (!(el.textContent || '').trim()) continue;
    if (el.closest('.ticker-stack')) continue;
    blocks.push({ el, r });
    if (blocks.length > 260) break;
  }
  const overlaps = [];
  for (let i = 0; i < blocks.length; i++) {
    for (let j = i + 1; j < blocks.length; j++) {
      const a = blocks[i], b = blocks[j];
      if (a.el.contains(b.el) || b.el.contains(a.el)) continue;
      const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
      const h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
      if (w <= 2 || h <= 2) continue;
      const area = w * h;
      const smaller = Math.min(a.r.width * a.r.height, b.r.width * b.r.height);
      if (area / smaller > 0.25) overlaps.push([desc(a.el).text, desc(b.el).text, Math.round(area)]);
    }
  }
  out.overlaps = lim(overlaps, 10);
  out.overlapCount = overlaps.length;

  // Contrast of direct text runs against the composited background.
  // Canvas converts any CSS colour syntax (oklch, color-mix results, color()) to sRGB bytes.
  const colorCanvas = document.createElement('canvas');
  colorCanvas.width = 1;
  colorCanvas.height = 1;
  const colorCtx = colorCanvas.getContext('2d', { willReadFrequently: true });
  const colorCache = new Map();
  const parseColor = (s) => {
    if (colorCache.has(s)) return colorCache.get(s);
    colorCtx.clearRect(0, 0, 1, 1);
    colorCtx.fillStyle = '#000000';
    colorCtx.fillStyle = s;
    colorCtx.fillRect(0, 0, 1, 1);
    const px = colorCtx.getImageData(0, 0, 1, 1).data;
    const c = { r: px[0], g: px[1], b: px[2], a: px[3] / 255 };
    colorCache.set(s, c);
    return c;
  };
  const over = (fg, bg) => ({
    r: fg.r * fg.a + bg.r * (1 - fg.a),
    g: fg.g * fg.a + bg.g * (1 - fg.a),
    b: fg.b * fg.a + bg.b * (1 - fg.a),
    a: 1,
  });
  const lum = (c) => {
    const f = (v) => {
      const x = v / 255;
      return x <= 0.03928 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
    };
    return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
  };
  const ratio = (a, b) => {
    const la = lum(a), lb = lum(b);
    const hi = Math.max(la, lb), lo = Math.min(la, lb);
    return (hi + 0.05) / (lo + 0.05);
  };
  const bgOf = (el) => {
    const layers = [];
    let n = el;
    while (n && n.nodeType === 1) {
      const cs = getComputedStyle(n);
      const c = parseColor(cs.backgroundColor);
      if (c && c.a > 0) layers.push(c);
      if (c && c.a >= 0.999) break;
      n = n.parentElement;
    }
    let acc = { r: 255, g: 255, b: 255, a: 1 };
    for (let i = layers.length - 1; i >= 0; i--) acc = over(layers[i], acc);
    return acc;
  };
  const lowContrast = [];
  for (const el of document.querySelectorAll('body *')) {
    const direct = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim().length > 0);
    if (!direct) continue;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) continue;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || cs.display === 'none' || Number(cs.opacity) === 0) continue;
    const fg = parseColor(cs.color);
    if (!fg) continue;
    const bg = bgOf(el);
    const text = (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 50);
    const sizePx = parseFloat(cs.fontSize);
    const bold = Number(cs.fontWeight) >= 700;
    const large = sizePx >= 24 || (sizePx >= 18.66 && bold);
    const r2 = ratio(over(fg, bg), bg);
    const need = large ? 3 : 4.5;
    if (r2 < need) {
      lowContrast.push({
        ...desc(el),
        ratio: Number(r2.toFixed(2)),
        need,
        sizePx: Number(sizePx.toFixed(1)),
        color: cs.color,
        bg: `rgb(${Math.round(bg.r)}, ${Math.round(bg.g)}, ${Math.round(bg.b)})`,
      });
    }
  }
  out.lowContrast = lim(lowContrast, 14);
  out.lowContrastCount = lowContrast.length;

  // Interactive furniture the report must describe.
  const header = document.querySelector('site-header');
  const switcher = document.querySelector('lang-switcher');
  out.langSwitcher = switcher
    ? [...switcher.querySelectorAll('a')].map((a) => {
        const r = a.getBoundingClientRect();
        const cs = getComputedStyle(a);
        return {
          href: a.getAttribute('href'),
          text: a.textContent.trim(),
          box: [Math.round(r.width), Math.round(r.height)],
          border: cs.borderTopWidth + ' ' + cs.borderTopStyle + ' ' + cs.borderTopColor,
          background: cs.backgroundColor,
          color: cs.color,
          decoration: cs.textDecorationLine,
          padding: cs.padding,
        };
      })
    : null;
  out.headerPresent = Boolean(header);
  out.themeToggle = document.querySelector('#theme-toggle') ? true : false;
  out.searchInput = document.querySelector('#search-input')
    ? {
        placeholder: document.querySelector('#search-input').placeholder,
        box: (() => {
          const r = document.querySelector('#search-input').getBoundingClientRect();
          return [Math.round(r.width), Math.round(r.height)];
        })(),
      }
    : null;
  const ticker = document.querySelector('.ticker-stack');
  out.ticker = ticker
    ? {
        lines: [...ticker.querySelectorAll('p')].map((p) => p.textContent.trim()),
        box: (() => {
          const r = ticker.getBoundingClientRect();
          return [Math.round(r.width), Math.round(r.height)];
        })(),
        scrollHeight: ticker.scrollHeight,
        clientHeight: ticker.clientHeight,
      }
    : null;

  // Quizzes.
  out.forms = [...document.querySelectorAll('form')].map((f) => ({
    id: f.id,
    cls: typeof f.className === 'string' ? f.className.slice(0, 60) : '',
    controls: f.querySelectorAll('input,button,select').length,
    buttons: f.querySelectorAll('button').length,
    radios: f.querySelectorAll('input[type=radio]').length,
    checkboxes: f.querySelectorAll('input[type=checkbox]').length,
  }));

  out.bodyText = (document.body.innerText || '').replace(/\n{2,}/g, '\n').slice(0, DEEP ? 12000 : 0);

  if (DEEP) {
    const EN = [
      'Switch language',
      'Invert theme',
      'Search keyword, topic, text',
      "Post doesn't exist in specified language",
      'Choose a language for',
      'Published',
      'Updated',
      'choose a language',
      'Caution',
      'Important',
      'Note',
      'Tip',
      'Warning',
    ];
    const txt = document.body.innerText || '';
    out.englishHits = EN.filter((s) => txt.includes(s));
    out.docLang = document.documentElement.lang;
    out.metaDescription = document.querySelector('meta[name="description"]')?.getAttribute('content') ?? null;
    out.attrTexts = [...document.querySelectorAll('[aria-label],[title],[placeholder],img[alt]')].flatMap((el) =>
      ['aria-label', 'title', 'placeholder', 'alt']
        .filter((a) => el.hasAttribute(a) && el.getAttribute(a) !== '')
        .map((a) => ({ tag: el.tagName.toLowerCase(), attr: a, value: el.getAttribute(a) })),
    );
    out.links = [...new Set([...document.querySelectorAll('a[href]')].map((a) => a.getAttribute('href')))].filter(Boolean);
    out.hreflangs = [...document.querySelectorAll('a[hreflang]')].map((a) => ({
      href: a.getAttribute('href'),
      lang: a.getAttribute('hreflang'),
      current: a.getAttribute('aria-current'),
      text: a.textContent.trim(),
    }));
  }

  return out;
})()
