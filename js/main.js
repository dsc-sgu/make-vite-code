var { withTax } = require("js/price.js")
var { cart } = require("js/cart.js")

console.log(withTax(cart[0].price))

