import { TAX_RATE } from "js/constants.js"

export function withTax(price) {
  return price * (1 + TAX_RATE)
}
