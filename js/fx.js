// Visual effects kept in JS (canvas + WebGL); the Rust app calls these.

// Scroll-reveal: elements with data-rv="once|repeat" get class "vis" while visible.
// Optional data-m (rootMargin) and data-amt (threshold).
export function initReveal() {
  const seen = new WeakSet();
  const observers = {};
  const onHit = (entries, o) => {
    for (const { target, isIntersecting } of entries) {
      if (isIntersecting) {
        target.classList.add('vis');
        if (target.dataset.rv === 'once') o.unobserve(target);
      } else if (target.dataset.rv === 'repeat') {
        target.classList.remove('vis');
      }
    }
  };
  const watch = (el) => {
    if (seen.has(el)) return;
    seen.add(el);
    const margin = el.dataset.m || '0px';
    const amount = Number(el.dataset.amt || 0);
    const key = `${margin}|${amount}`;
    (observers[key] ||= new IntersectionObserver(onHit, { rootMargin: margin, threshold: amount })).observe(el);
  };
  const scan = (node) => {
    if (node.nodeType !== 1) return;
    if (node.matches('[data-rv]')) watch(node);
    node.querySelectorAll('[data-rv]').forEach(watch);
  };
  new MutationObserver((list) => list.forEach((m) => m.addedNodes.forEach(scan))).observe(document.body, {
    childList: true,
    subtree: true,
  });
  scan(document.body);
}

// ---- Black hole (port of BlackHole.jsx, props fixed to what page.tsx passes) ----
const BH = {
  particleCount: 900,
  colors: ['#B284FF', '#D6BEFF', '#FFFFFF'],
  tilt: 18,
  tiltSideway: 160,
  orbitSpeed: 4,
  pullSpeed: 0,
  outerRadius: 100,
  perspective: 1300,
  voidRadius: 8,
};
let bhStop = null;

export function unmountBlackHole() {
  if (bhStop) bhStop();
  bhStop = null;
}

export function mountBlackHole() {
  unmountBlackHole();
  const container = document.getElementById('bh');
  if (!container) return;
  const canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:absolute;top:0;left:0;width:100%;height:100%;display:block;pointer-events:none';
  container.appendChild(canvas);
  const ctx = canvas.getContext('2d', { alpha: true, desynchronized: true });
  if (!ctx) return;

  const { particleCount, colors, tilt, tiltSideway, orbitSpeed, perspective, voidRadius } = BH;
  const particleSize = 0.5 + (3 - 1) * (4 / 49); // particleSize=3
  const pullSpeed = BH.pullSpeed / 2;
  const trailAlpha = Math.max(0.02, 1 - (46 / 50) * 0.98); // trail=46
  const outerRadFor = (w, h) => {
    const base = w < 768 ? Math.sqrt(w * w + h * h) * 0.52 : w / 2;
    return voidRadius + (BH.outerRadius / 100) * (base - voidRadius);
  };

  let w = 0;
  let h = 0;
  let pts = [];
  const initParticles = () => {
    const outer = outerRadFor(w, h);
    pts = Array.from({ length: particleCount }, () => ({
      angle: Math.random() * Math.PI * 2,
      radius: voidRadius + Math.pow(Math.random(), 2) * (outer - voidRadius),
      height: (Math.random() - 0.5) * 16,
      speedOffset: 0.75 + Math.random() * 0.5,
      colorIdx: Math.floor(Math.random() * colors.length),
    }));
  };

  const ro = new ResizeObserver((entries) => {
    for (const { contentRect } of entries) {
      const { width, height } = contentRect;
      if (width === 0 || height === 0) continue;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      if (w !== width || h !== height) {
        w = width;
        h = height;
        initParticles();
      }
    }
  });
  ro.observe(container);

  const cosTilt = Math.cos((tilt * Math.PI) / 180);
  const sinTilt = Math.sin((tilt * Math.PI) / 180);
  const cosSide = Math.cos((tiltSideway * Math.PI) / 180);
  const sinSide = Math.sin((tiltSideway * Math.PI) / 180);

  let last = performance.now();
  let raf = 0;
  const draw = (now) => {
    raf = requestAnimationFrame(draw);
    const dt = Math.min((now - last) / 16.667, 3);
    last = now;
    if (w === 0 || h === 0 || pts.length === 0) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.globalAlpha = trailAlpha;
    ctx.fillStyle = '#000000';
    ctx.fillRect(0, 0, w, h);

    const outer = outerRadFor(w, h);
    const cx = w * 0.5;
    const cy = h * 0.5;
    const back = [];
    const front = [];

    for (const pt of pts) {
      const speedFactor = Math.sqrt(voidRadius / Math.max(pt.radius, 10));
      pt.angle += orbitSpeed * speedFactor * pt.speedOffset * 0.012 * dt;
      pt.radius -= pullSpeed * speedFactor * pt.speedOffset * dt;
      if (pt.radius < voidRadius) {
        pt.radius = voidRadius + 0.7 * (outer - voidRadius) + Math.random() * 0.3 * (outer - voidRadius);
        pt.angle = Math.random() * Math.PI * 2;
        pt.height = (Math.random() - 0.5) * 16;
        continue;
      }
      const xb = pt.radius * Math.cos(pt.angle);
      const yb = pt.height;
      const zb = pt.radius * Math.sin(pt.angle);
      const y1 = yb * cosTilt + zb * sinTilt;
      const z3d = -yb * sinTilt + zb * cosTilt;
      const x3d = xb * cosSide - y1 * sinSide;
      const y3d = xb * sinSide + y1 * cosSide;
      const scale = perspective / (perspective + z3d);
      const x = cx + x3d * scale;
      const y = cy + y3d * scale;
      if (x < -50 || x > w + 50 || y < -50 || y > h + 50) continue;
      const p = {
        x,
        y,
        size: Math.max(0.3, particleSize * scale),
        alpha: Math.max(0.35, 1 - ((z3d + outer) / (2 * outer)) * 0.45),
        z: z3d,
        colorIdx: pt.colorIdx,
      };
      (z3d >= 0 ? back : front).push(p);
    }

    for (const list of [back, front]) {
      list.sort((a, b) => b.z - a.z);
      const groups = {};
      for (const p of list) (groups[p.colorIdx] ||= []).push(p);
      for (const key in groups) {
        ctx.fillStyle = colors[key % colors.length];
        for (const p of groups[key]) {
          ctx.globalAlpha = p.alpha;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size, 0, Math.PI * 2);
          ctx.fill();
        }
      }
    }
    ctx.globalAlpha = 1;
  };
  raf = requestAnimationFrame(draw);

  bhStop = () => {
    cancelAnimationFrame(raf);
    ro.disconnect();
    canvas.remove();
  };
}

// ---- Lanyard band (port of band/App.js): desktop only, three.js loaded on demand ----
const BAND = {
  frontImage: '/assets/PP.png',
  backImage: '/assets/PP2.png',
  imageFit: 'cover',
  cardColor: '#ffffff',
  orientation: 'portrait',
  finish: 'glossy',
  cornerRadius: 0.3,
  size: 0.55,
  anchor: 'right',
  strapLength: 0.6,
  strapImage: '/assets/bandd.png',
  strapColor: '#111111',
  strapWidth: 0.65,
  metal: 'silver',
  gravity: 1,
  damping: 0.5,
  elasticity: 0.5,
  breeze: 0.5,
  interactive: true,
  intro: true,
};
let bandStop = null;

export function unmountBand() {
  if (bandStop) bandStop();
  bandStop = null;
}

export function mountBand() {
  unmountBand();
  const container = document.getElementById('band');
  if (!container) return;

  let dispose = null;
  let loading = false;
  let dead = false;
  const sync = async () => {
    const mobile = window.innerWidth < 768;
    if (mobile && dispose) {
      dispose();
      dispose = null;
    } else if (!mobile && !dispose && !loading) {
      loading = true;
      try {
        const { mountLanyard } = await import('/lanyard.js');
        // may have unmounted or gone mobile while three.js was loading
        if (!dead && window.innerWidth >= 768 && !dispose) dispose = mountLanyard(container, BAND) || null;
      } finally {
        loading = false;
      }
    }
  };
  window.addEventListener('resize', sync);
  sync();

  bandStop = () => {
    dead = true;
    window.removeEventListener('resize', sync);
    if (dispose) dispose();
    dispose = null;
  };
}
