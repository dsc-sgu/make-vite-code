import { buildReceipt, formatMoney } from "js/lib/shop.js"
import { makeSlug } from "js/lib/text.js"

const order = {
  customer: "Ada Lovelace",
  items: [
    { name: "Oolong Tea", price: 390, quantity: 2 },
    { name: "Lemon Cake", price: 250, quantity: 1 },
  ],
}

console.log(makeSlug(order.customer))
console.log(formatMoney(buildReceipt(order).total))
