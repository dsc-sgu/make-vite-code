export const catalog = [
  { sku: "tea-oolong", name: "Oolong Tea", price: 390, category: "tea" },
  { sku: "tea-matcha", name: "Ceremonial Matcha", price: 540, category: "tea" },
  { sku: "cake-lemon", name: "Lemon Cake", price: 250, category: "dessert" },
  { sku: "jam-orange", name: "Orange Jam", price: 180, category: "pantry" },
]

export function findProduct(sku) {
  return catalog.find((product) => product.sku === sku)
}

export function productName(sku) {
  return findProduct(sku).name
}

export function productPrice(sku) {
  return findProduct(sku).price
}

export function productCategory(sku) {
  return findProduct(sku).category
}

export function featuredSkus() {
  return catalog.slice(0, 2).map((product) => product.sku)
}

export function premiumProducts() {
  return catalog.filter((product) => product.price > 400)
}

export function pantryProducts() {
  return catalog.filter((product) => product.category === "pantry")
}

export function cheapestProduct() {
  return catalog[0]
}

export function expensiveProductNames() {
  return premiumProducts().map((product) => product.name)
}

export function teaProducts() {
  return catalog.filter((product) => product.category === "tea")
}

export function dessertProducts() {
  return catalog.filter((product) => product.category === "dessert")
}

export function pantryNames() {
  return pantryProducts().map((product) => product.name)
}

export function allSkus() {
  return catalog.map((product) => product.sku)
}

export function averageCatalogPrice() {
  return catalog.reduce((sum, product) => sum + product.price, 0) / catalog.length
}

export function categoryCount() {
  return new Set(catalog.map((product) => product.category)).size
}
