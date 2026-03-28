function springDiscount(subtotal) {
  return subtotal * 0.1
}

function vipDiscount(subtotal) {
  return subtotal * 0.05
}

function bulkDiscount(subtotal) {
  return subtotal * 0.03
}

export function couponDiscount(code, subtotal) {
  if (code === "SPRING") {
    return springDiscount(subtotal)
  }

  if (code === "VIP") {
    return vipDiscount(subtotal)
  }

  return 0
}

export function customerDiscount(tier, subtotal) {
  if (tier === "vip") {
    return vipDiscount(subtotal)
  }

  if (tier === "bulk") {
    return bulkDiscount(subtotal)
  }

  return 0
}

export function bestDiscount(customer, subtotal) {
  const byCoupon = couponDiscount(customer.coupon, subtotal)
  const byTier = customerDiscount(customer.tier, subtotal)

  if (byCoupon > byTier) {
    return byCoupon
  }

  return byTier
}

export function loyaltyPoints(subtotal) {
  return Math.floor(subtotal / 10)
}

export function couponLabel(code) {
  return `Coupon ${code}`
}

export function hasDiscount(customer) {
  return customer.tier === "vip" || customer.coupon === "SPRING"
}

export function discountNarrative(customer, subtotal) {
  return `${customer.tier}:${bestDiscount(customer, subtotal)}`
}

export function couponTier(code) {
  if (code === "SPRING") {
    return "seasonal"
  }

  if (code === "VIP") {
    return "loyalty"
  }

  return "none"
}

export function couponBadge(code) {
  return `badge-${couponTier(code)}`
}

export function discountCaps() {
  return [25, 40, 60]
}
