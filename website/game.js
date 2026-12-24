// The playable board: Easy, by the same rules as src/game.rs.
const SIDE = 9, MINES = 10
const FLAG = '<svg viewBox="0 0 12 14" aria-hidden="true"><path d="M2 1v12" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M2 1.4 11 5 2 8.8z" fill="currentColor"/></svg>'
const EMOJI = ['💣', '💥', '🧨', '🔥', '☠️', '👾', '👻', '🦠', '💩', '🐙', '🦈', '🌶️', '🍄', '🎃', '🪩', '🌋', '🐝', '🥦']
const $ = id => document.getElementById(id)

const board = $('board'), table = $('table')
let mine = EMOJI[0], cells, phase, started, stopped, timer

const around = i => {
  const x = i % SIDE, y = (i / SIDE) | 0, out = []
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
    const nx = x + dx, ny = y + dy
    if ((dx || dy) && nx >= 0 && ny >= 0 && nx < SIDE && ny < SIDE) out.push(ny * SIDE + nx)
  }
  return out
}

const buttons = Array.from({ length: SIDE * SIDE }, (_, i) => {
  const b = document.createElement('button')
  b.type = 'button'
  b.tabIndex = i === 40 ? 0 : -1
  b.style.setProperty('--along', `${((i % SIDE + (i / SIDE | 0)) / (2 * SIDE - 2) * 100).toFixed(0)}%`)
  board.append(b)
  return b
})

function reset() {
  cells = buttons.map(() => ({ mine: false, open: false, flag: false, near: 0 }))
  phase = 'ready'
  started = stopped = 0
  clearInterval(timer)
  $('status').textContent = ''
  buttons.forEach(b => b.style.removeProperty('--wait'))
  draw()
}

/** Lays the mines clear of the first press and the cells around it. */
function lay(first) {
  const clear = new Set([first, ...around(first)])
  const free = cells.map((_, i) => i).filter(i => !clear.has(i))
  for (let n = 0; n < MINES; n++) cells[free.splice(Math.random() * free.length | 0, 1)[0]].mine = true
  cells.forEach((c, i) => { c.near = around(i).filter(k => cells[k].mine).length })
}

function press(i) {
  if (phase === 'won' || phase === 'lost') return
  const cell = cells[i]
  if (cell.flag) return
  let queue = [i]
  if (cell.open) {
    // A number whose flags are all down opens the rest around it.
    const near = around(i)
    if (near.filter(k => cells[k].flag).length !== cell.near) return
    queue = near.filter(k => !cells[k].open && !cells[k].flag)
  }
  if (phase === 'ready') {
    lay(i)
    phase = 'playing'
    started = performance.now()
    timer = setInterval(clock, 250)
  }
  while (queue.length) {
    const k = queue.pop(), c = cells[k]
    if (c.open || c.flag) continue
    c.open = true
    const away = Math.hypot(k % SIDE - i % SIDE, (k / SIDE | 0) - (i / SIDE | 0))
    buttons[k].style.setProperty('--wait', `${(away * 28).toFixed(0)}ms`)
    if (c.mine) { c.hit = true; phase = 'lost' }
    else if (!c.near) queue.push(...around(k))
  }
  if (phase === 'playing' && cells.every(c => c.open || c.mine)) {
    phase = 'won'
    cells.forEach(c => { c.flag = c.mine })
  }
  if (phase !== 'playing') {
    stopped = performance.now()
    clearInterval(timer)
    $('status').textContent = phase === 'won' ? `Cleared in ${time()}.` : `You hit a ${mine}`
  }
  draw()
}

function flag(i) {
  if (phase === 'won' || phase === 'lost' || cells[i].open) return
  cells[i].flag = !cells[i].flag
  draw()
}

const time = () => {
  const s = started ? ((stopped || performance.now()) - started) / 1000 | 0 : 0
  return `${s / 60 | 0}:${String(s % 60).padStart(2, '0')}`
}
const clock = () => { $('time').textContent = time() }

function draw() {
  const lost = phase === 'lost'
  cells.forEach((c, i) => {
    const bare = c.open || (lost && c.mine && !c.flag), wrong = lost && c.flag && !c.mine
    const b = buttons[i]
    b.className = ['cell', bare && 'open', c.hit && 'hit', c.flag && 'flag', wrong && 'wrong', bare && c.near && !c.mine && `n${c.near}`].filter(Boolean).join(' ')
    b.innerHTML = bare ? `<span>${c.mine ? mine : c.near || ''}</span>` : c.flag ? `<span class="mark">${FLAG}</span>` : ''
    const what = bare ? (c.mine ? 'mine' : c.near ? `${c.near} nearby` : 'empty') : c.flag ? 'flag' : 'covered'
    b.setAttribute('aria-label', `Row ${(i / SIDE | 0) + 1}, column ${i % SIDE + 1}, ${what}`)
  })
  $('left').textContent = MINES - cells.filter(c => c.flag).length
  $('again').textContent = { won: '😎', lost: '😵' }[phase] ?? '🙂'
  clock()
}

// Mouse, touch and keyboard
const at = e => buttons.indexOf(e.target.closest('.cell'))
let hold, held = false
board.addEventListener('click', e => {
  if (held) { held = false; return }
  if (at(e) >= 0) press(at(e))
})
board.addEventListener('contextmenu', e => {
  e.preventDefault()
  // Touch has its own press and hold, and some browsers send this for it too.
  if (e.pointerType !== 'touch' && !hold && !held && at(e) >= 0) flag(at(e))
})
board.addEventListener('pointerdown', e => {
  held = false
  if (e.pointerType !== 'touch' || at(e) < 0) return
  const i = at(e)
  hold = setTimeout(() => { hold = 0; held = true; flag(i); navigator.vibrate?.(10) }, 350)
})
for (const end of ['pointerup', 'pointercancel', 'pointerleave']) board.addEventListener(end, () => { clearTimeout(hold); hold = 0 })
board.addEventListener('keydown', e => {
  const i = at(e), x = i % SIDE
  if (i < 0 || e.metaKey || e.ctrlKey || e.altKey) return
  const to = { ArrowLeft: x > 0 ? i - 1 : i, ArrowRight: x < SIDE - 1 ? i + 1 : i, ArrowUp: i >= SIDE ? i - SIDE : i, ArrowDown: i < SIDE * (SIDE - 1) ? i + SIDE : i }[e.key]
  if (to !== undefined) {
    e.preventDefault()
    buttons[i].tabIndex = -1
    buttons[to].tabIndex = 0
    buttons[to].focus()
  } else if (e.key.toLowerCase() === 'f') flag(i)
})
$('again').addEventListener('click', reset)

/** Makes `group`'s buttons behave as radio buttons, with arrow keys between them. */
function choose(group, pick) {
  const all = [...group.querySelectorAll('button')]
  const select = b => {
    all.forEach(o => { o.setAttribute('aria-checked', o === b); o.tabIndex = o === b ? 0 : -1 })
    pick(b)
  }
  all.forEach((b, i) => {
    b.tabIndex = b.getAttribute('aria-checked') === 'true' ? 0 : -1
    b.addEventListener('click', () => select(b))
    b.addEventListener('keydown', e => {
      const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]
      if (!step) return
      e.preventDefault()
      const next = all[(i + step + all.length) % all.length]
      next.focus()
      select(next)
    })
  })
}

$('emoji').innerHTML = EMOJI.map((e, i) => `<button type="button" role="radio" aria-checked="${i === 0}">${e}</button>`).join('')
choose($('emoji'), b => {
  mine = b.textContent
  if (phase === 'lost') $('status').textContent = `You hit a ${mine}`
  draw()
})
document.querySelectorAll('.mini').forEach(mini => {
  mini.innerHTML = ['', '', 'open n1:1', 'open', '', 'flag', 'open n2:2', 'open n1:1'].map((c, i) => {
    const [look, n = ''] = c.split(':')
    return `<span class="cell ${look}" style="--along:${i * 12}%">${look === 'flag' ? `<span class="mark">${FLAG}</span>` : `<span>${n}</span>`}</span>`
  }).join('')
})
choose(document.querySelector('.themes'), b => { table.dataset.theme = b.dataset.theme })
reset()
