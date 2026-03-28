import { DELIVERY_DAYS, STORE_NAME, SUPPORT_EMAIL } from "js/constants.js"
import { bestDiscount } from "js/lib/coupons.js"
import { findProduct, productCategory } from "js/lib/catalog.js"
import { grossTotal } from "js/lib/money.js"
import { deliveryPromise } from "js/lib/shipping.js"
import { capitalize, joinLabels } from "js/lib/text.js"
import { checkoutAccent } from "js/lib/theme.js"

function cartLine(item) {
  const product = findProduct(item.sku)

  return {
    sku: item.sku,
    name: product.name,
    category: productCategory(item.sku),
    quantity: item.quantity,
    lineTotal: product.price * item.quantity,
  }
}

function cartLines(cart) {
  return cart.map(cartLine)
}

function subtotal(lines) {
  return lines.reduce((sum, line) => sum + line.lineTotal, 0)
}

function categorySummary(lines) {
  return joinLabels(lines.map((line) => line.category))
}

function customerLabel(customer) {
  return `${capitalize(customer.name)} from ${STORE_NAME}`
}

function supportLabel() {
  return `Questions? ${SUPPORT_EMAIL}`
}

export function buildCheckoutSummary(customer, cart) {
  const lines = cartLines(cart)
  const rawSubtotal = subtotal(lines)
  const discount = bestDiscount(customer, rawSubtotal)
  const discountedSubtotal = rawSubtotal - discount

  return {
    customerLabel: customerLabel(customer),
    lines,
    categories: categorySummary(lines),
    support: supportLabel(),
    accent: checkoutAccent(customer.tier),
    deliveryMessage: deliveryPromise(DELIVERY_DAYS),
    deliveryEstimate: DELIVERY_DAYS,
    subtotal: discountedSubtotal,
    total: grossTotal(discountedSubtotal),
  }
}

export function checkoutHeadline(customer) {
  return `Checkout for ${capitalize(customer.name)}`
}

export function checkoutMetrics(cart) {
  const lines = cartLines(cart)

  return {
    count: lines.length,
    subtotal: subtotal(lines),
  }
}

export function emptyCartLabel() {
  return "Your cart is empty"
}

export function deliveryWindowLabel() {
  return `${DELIVERY_DAYS} day delivery`
}
