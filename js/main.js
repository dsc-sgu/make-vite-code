import { formatMoney } from "js/lib/money.js"
import { buildCheckoutSummary } from "js/lib/checkout.js"
import { makeSlug } from "js/lib/text.js"

const cart = [
  { sku: "tea-oolong", quantity: 2 },
  { sku: "cake-lemon", quantity: 1 },
]

const customer = {
  name: "Ada Lovelace",
  tier: "vip",
  coupon: "SPRING",
}

const summary = buildCheckoutSummary(customer, cart)

console.log(makeSlug(summary.customerLabel))
console.log(formatMoney(summary.total))
