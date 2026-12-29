export function reorderItems<T>(items: readonly T[], fromIndex: number, toIndex: number): T[] {
  if (
    fromIndex === toIndex ||
    fromIndex < 0 ||
    toIndex < 0 ||
    fromIndex >= items.length ||
    toIndex >= items.length
  ) {
    return [...items];
  }

  const next = [...items];
  const [moved] = next.splice(fromIndex, 1);
  next.splice(toIndex, 0, moved);
  return next;
}

export function moveItemUp<T>(items: readonly T[], index: number): T[] {
  if (index <= 0 || index >= items.length) {
    return [...items];
  }
  return reorderItems(items, index, index - 1);
}

export function moveItemDown<T>(items: readonly T[], index: number): T[] {
  if (index < 0 || index >= items.length - 1) {
    return [...items];
  }
  return reorderItems(items, index, index + 1);
}

export interface UrlValidationResult {
  valid: boolean;
  normalized: string;
  errorKey?: "validation.urlRequired" | "validation.urlInvalid";
}

export function validateConnectionUrl(rawUrl: string): UrlValidationResult {
  const trimmed = rawUrl.trim();
  if (!trimmed) {
    return {
      valid: false,
      normalized: "",
      errorKey: "validation.urlRequired",
    };
  }

  try {
    const parsed = new URL(trimmed);
    if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
      return {
        valid: false,
        normalized: trimmed,
        errorKey: "validation.urlInvalid",
      };
    }

    if (!parsed.hostname) {
      return {
        valid: false,
        normalized: trimmed,
        errorKey: "validation.urlInvalid",
      };
    }

    const normalized =
      trimmed.endsWith("/") && parsed.pathname === "/" && !parsed.search && !parsed.hash
        ? trimmed.slice(0, -1)
        : trimmed;

    return {
      valid: true,
      normalized,
    };
  } catch {
    return {
      valid: false,
      normalized: trimmed,
      errorKey: "validation.urlInvalid",
    };
  }
}
