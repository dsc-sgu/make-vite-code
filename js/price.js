var { TAX } = require("js/constants.js")

exports.withTax = function (price) {
  return price * (1 + TAX)
}

