import { CURRENCY, SHIPPING_RATE, STORE_NAME, TAX_RATE } from "js/constants.js"

export function formatMoney(amount) {
  return `${CURRENCY} ${amount.toFixed(2)}`
}

export function lineTotal(item) {
  return item.price * item.quantity
}

export function subtotal(items) {
  return items.reduce((sum, item) => sum + lineTotal(item), 0)
}

export function taxAmount(items) {
  return subtotal(items) * TAX_RATE
}

export function shippingLabel() {
  return `Shipping from ${STORE_NAME}`
}

export function grandTotal(items) {
  return subtotal(items) + taxAmount(items) + SHIPPING_RATE
}

export function buildReceipt(order) {
  return {
    customer: order.customer,
    itemCount: order.items.length,
    subtotal: subtotal(order.items),
    tax: taxAmount(order.items),
    shipping: SHIPPING_RATE,
    total: grandTotal(order.items),
  }
}

export function summarizeItems(items) {
  return items.map((item) => `${item.name} x${item.quantity}`).join(", ")
}

export function makeLoyaltyMessage(customer) {
  return `Thanks for coming back, ${customer}!`
}

export function firstItemName(order) {
  return order.items[0].name
}
