import { CURRENCY, SHIPPING_RATE, STORE_NAME, TAX_RATE } from "js/constants.js"

export function formatMoney(amount) {
  return `${CURRENCY} ${amount.toFixed(2)}`
}

function lineTotal(item) {
  return item.price * item.quantity
}

function subtotal(items) {
  return items.reduce((sum, item) => sum + lineTotal(item), 0)
}

function taxAmount(items) {
  return subtotal(items) * TAX_RATE
}

export function shippingLabel() {
  return `Shipping from ${STORE_NAME}`
}

function grandTotal(items) {
  return subtotal(items) + taxAmount(items) + SHIPPING_RATE
}

function formatCustomerBadge(customer) {
  return `[VIP] ${customer}`
}

function internalDebugTotal(items) {
  return subtotal(items) + 999
}

export function buildReceipt(order) {
  return {
    customer: formatCustomerBadge(order.customer),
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
