// Behind the headline: a board that opens in slow ripples and closes again.
{
  const canvas = document.getElementById('field'), ctx = canvas.getContext('2d')
  const STEP = 46, GAP = 4, LIFE = 9, SPEED = 260
  const still = matchMedia('(prefers-reduced-motion: reduce)'), dark = matchMedia('(prefers-color-scheme: dark)')
  let w = 0, h = 0, ripples = [], next = 0, frame = 0, seen = true

  const size = () => {
    const dpr = Math.min(devicePixelRatio, 2)
    w = canvas.clientWidth; h = canvas.clientHeight
    canvas.width = w * dpr; canvas.height = h * dpr
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    paint(0)
  }

  /** How open a tile is, 0 to 1: a ripple passes, holds, and lets it close. */
  const opened = (x, y, now) => {
    let most = 0
    for (const r of ripples) {
      const t = now - r.at - Math.hypot(x - r.x, y - r.y) / SPEED
      if (t > 0 && t < LIFE) most = Math.max(most, Math.min(1, t / 0.5, (LIFE - t) / 4) * r.reach(x, y))
    }
    return most
  }

  function paint(now) {
    ctx.clearRect(0, 0, w, h)
    const base = dark.matches ? 0.30 : 0.34
    const left = (w % STEP) / 2 - STEP
    for (let y = -STEP / 2; y < h; y += STEP) for (let x = left; x < w; x += STEP) {
      const along = (x / w + y / h) / 2
      // Quiet in the middle, where the words are.
      const quiet = Math.min(1, Math.hypot((x + STEP / 2 - w / 2) / (w * 0.42), (y - 210) / 330)) ** 2
      const alpha = base * (0.12 + 0.88 * quiet) * (1 - 0.82 * opened(x, y, now))
      ctx.fillStyle = `hsl(${208 + 38 * along} 92% ${dark.matches ? 58 : 68}% / ${alpha})`
      ctx.beginPath()
      ctx.roundRect(x, y, STEP - GAP, STEP - GAP, 10)
      ctx.fill()
    }
  }

  function tick(ms) {
    const now = ms / 1000
    if (now > next) {
      const x = Math.random() * w, y = Math.random() * h * 0.7, far = 180 + Math.random() * 260
      ripples = ripples.filter(r => now - r.at < LIFE + 4)
      ripples.push({ x, y, at: now, reach: (a, b) => Math.max(0, Math.min(1, (far - Math.hypot(a - x, b - y)) / 90)) })
      next = now + 2.4
    }
    paint(now)
    frame = requestAnimationFrame(tick)
  }

  const run = () => {
    cancelAnimationFrame(frame)
    if (still.matches || !seen) paint(0)
    else frame = requestAnimationFrame(tick)
  }
  new ResizeObserver(size).observe(canvas)
  new IntersectionObserver(([e]) => { seen = e.isIntersecting; run() }).observe(canvas)
  still.addEventListener('change', run)
  dark.addEventListener('change', run)
}
