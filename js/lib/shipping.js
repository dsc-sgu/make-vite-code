function priorityWindow(days) {
  return `${days}-${days + 1} days`
}

export function deliveryPromise(days) {
  return `Estimated delivery in ${priorityWindow(days)}`
}

export function warehouseLabel() {
  return "North Warehouse"
}

export function routeDescription() {
  return "Courier pickup -> sorting center -> local van"
}

export function fragileItemNotice() {
  return "Packed separately for fragile goods"
}

export function coldChainNotice() {
  return "Temperature-controlled transport enabled"
}

export function dispatchCutoff() {
  return "Orders before 14:00 ship same day"
}

export function weekendPolicy() {
  return "Weekend delivery in selected areas"
}

export function ruralSurcharge() {
  return 80
}

export function urbanSurcharge() {
  return 0
}

export function pickupWindow() {
  return "10:00-19:00"
}

export function packageSizes() {
  return ["small", "medium", "gift"]
}
