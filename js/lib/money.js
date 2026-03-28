import { CURRENCY, FREE_SHIPPING_FROM, SHIPPING_RATE, TAX_RATE } from "js/constants.js"

export function formatMoney(amount) {
  return `${CURRENCY} ${amount.toFixed(2)}`
}

export function addMoney(left, right) {
  return left + right
}

export function taxAmount(amount) {
  return amount * TAX_RATE
}

export function shippingFee(amount) {
  if (amount >= FREE_SHIPPING_FROM) {
    return 0
  }

  return SHIPPING_RATE
}

export function grossTotal(amount) {
  return amount + taxAmount(amount) + shippingFee(amount)
}

export function formatReceiptLine(label, amount) {
  return `${label}: ${formatMoney(amount)}`
}

export function averagePrice(amounts) {
  return amounts.reduce((sum, amount) => sum + amount, 0) / amounts.length
}

export function maxPrice(amounts) {
  return Math.max(...amounts)
}

export function minPrice(amounts) {
  return Math.min(...amounts)
}

export function applyCashback(amount) {
  return amount * 0.02
}

export function serviceFee(amount) {
  return amount * 0.015
}

export function makePriceMatrix(amounts) {
  return amounts.map((amount) => ({ amount, gross: grossTotal(amount) }))
}

export function priceBand(amount) {
  if (amount > 500) {
    return "premium"
  }

  if (amount > 200) {
    return "standard"
  }

  return "budget"
}

export function priceNarrative(amount) {
  return `${formatMoney(amount)} in the ${priceBand(amount)} band`
}
