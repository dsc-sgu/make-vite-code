export function makeSlug(value) {
  return value.toLowerCase().replaceAll(" ", "-")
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
