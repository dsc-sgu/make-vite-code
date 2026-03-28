function toneWeight(tier) {
  if (tier === "vip") {
    return "gold"
  }

  if (tier === "bulk") {
    return "copper"
  }

  return "linen"
}

export function checkoutAccent(tier) {
  return `accent-${toneWeight(tier)}`
}

export function accentHex(tier) {
  if (tier === "vip") {
    return "#c79a2b"
  }

  if (tier === "bulk") {
    return "#9a5d24"
  }

  return "#d8d0c2"
}

export function panelShadow() {
  return "0 18px 40px rgba(30, 20, 10, 0.18)"
}

export function borderRadius() {
  return "22px"
}

export function cardBackground() {
  return "linear-gradient(180deg, #fffdf8 0%, #f5efe4 100%)"
}

export function heroPattern() {
  return "radial-gradient(circle at top left, #f7e6b5 0%, transparent 45%)"
}

export function buttonTone() {
  return "sand"
}

export function captionTone() {
  return "muted-brown"
}

export function badgeTone() {
  return "warm-amber"
}

export function sectionGap() {
  return 24
}

export function typeScale() {
  return [14, 16, 20, 28]
}
