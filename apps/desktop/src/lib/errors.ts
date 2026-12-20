/** Normalize Tauri/invoke failures into a readable message. */
export function invokeErrorMessage(
  cause: unknown,
  fallback = "Algo deu errado.",
): string {
  if (cause instanceof Error && cause.message.trim()) {
    return cause.message;
  }
  if (typeof cause === "string" && cause.trim()) {
    return cause;
  }
  if (cause && typeof cause === "object") {
    const record = cause as Record<string, unknown>;
    for (const key of ["message", "error", "msg"]) {
      const value = record[key];
      if (typeof value === "string" && value.trim()) {
        return value;
      }
    }
  }
  const text = String(cause ?? "").trim();
  if (text && text !== "[object Object]") {
    return text;
  }
  return fallback;
}
