import { describe, expect, it } from "vite-plus/test";
import { moveItemDown, moveItemUp, reorderItems, validateConnectionUrl } from "./reorder";

describe("connection reordering utilities", () => {
  const sample = ["local-ip", "ha-local", "cloudflare"];

  it("reorders items without mutating the original array", () => {
    const result = reorderItems(sample, 2, 0);
    expect(result).toEqual(["cloudflare", "local-ip", "ha-local"]);
    expect(sample).toEqual(["local-ip", "ha-local", "cloudflare"]);
  });

  it("ignores out-of-bounds or no-op reorder requests", () => {
    expect(reorderItems(sample, 1, 1)).toEqual(sample);
    expect(reorderItems(sample, -1, 1)).toEqual(sample);
    expect(reorderItems(sample, 0, 5)).toEqual(sample);
  });

  it("moves items up and down within bounds", () => {
    expect(moveItemUp(sample, 0)).toEqual(sample);
    expect(moveItemUp(sample, 1)).toEqual(["ha-local", "local-ip", "cloudflare"]);
    expect(moveItemDown(sample, 2)).toEqual(sample);
    expect(moveItemDown(sample, 0)).toEqual(["ha-local", "local-ip", "cloudflare"]);
  });
});

describe("validateConnectionUrl", () => {
  it("accepts valid http and https URLs and strips trailing root slash", () => {
    expect(validateConnectionUrl("http://192.168.1.50:8123/")).toEqual({
      valid: true,
      normalized: "http://192.168.1.50:8123",
    });
    expect(validateConnectionUrl("https://ha.example.com")).toEqual({
      valid: true,
      normalized: "https://ha.example.com",
    });
  });

  it("rejects empty, non-http, or malformed URLs", () => {
    expect(validateConnectionUrl("   ").valid).toBe(false);
    expect(validateConnectionUrl("ftp://homeassistant.local").valid).toBe(false);
    expect(validateConnectionUrl("homeassistant.local:8123").valid).toBe(false);
  });
});
