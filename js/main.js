import { withTax } from "js/price.js"
import { cart } from "js/cart.js"

console.log(withTax(cart[0].price))
