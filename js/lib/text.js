export function makeSlug(value) {
  return value.toLowerCase().replaceAll(" ", "-")
}

export function capitalize(value) {
  return value
    .split(" ")
    .map((part) => part[0].toUpperCase() + part.slice(1).toLowerCase())
    .join(" ")
}

export function joinLabels(values) {
  return values.join(", ")
}

export function scream(value) {
  return value.toUpperCase() + "!"
}

export function padLeft(value) {
  return `*** ${value}`
}

export function trimLines(value) {
  return value.trim()
}

export function firstWord(value) {
  return value.split(" ")[0]
}

export function truncateLabel(value) {
  return `${value.slice(0, 12)}...`
}

export function titleCaps(value) {
  return value.replaceAll("-", " ").toUpperCase()
}

export function textFrame(value) {
  return `[ ${value} ]`
}

export function codeSample(value) {
  return `code:${value}`
}
