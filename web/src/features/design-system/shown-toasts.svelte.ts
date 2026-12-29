export type ToastKind = "success" | "warning" | "error";
export type ShownToast = { kind: ToastKind; message: string };

let shown = $state.raw<ShownToast[]>([]);

export function shownToasts(): ShownToast[] {
  return shown;
}

export function showToast(kind: ToastKind, message: string) {
  shown = [...shown, { kind, message }];
}

export function closeToast(closing: ShownToast) {
  shown = shown.filter((toast) => toast !== closing);
}
