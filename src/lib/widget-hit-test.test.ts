import { describe, expect, it } from "vitest";
import { isPointInsideWidget } from "./widget-hit-test";

const card = { width: 320, height: 320, scaleFactor: 1, expanded: true, sidebarDocked: true };

describe("widget pointer bounds", () => {
  it("keeps clicks at the original rounded square edge inside the expanded interaction area", () => {
    expect(isPointInsideWidget({ ...card, x: 317, y: 297 })).toBe(true);
    expect(isPointInsideWidget({ ...card, x: 297, y: 317 })).toBe(true);
  });

  it("does not immediately collapse while native resize still reports the small window", () => {
    expect(isPointInsideWidget({ ...card, width: 46, height: 46, x: 23, y: 23 })).toBe(true);
  });

  it("supports physical coordinates on Retina displays", () => {
    expect(isPointInsideWidget({ ...card, width: 640, height: 640, scaleFactor: 2, x: 634, y: 594 })).toBe(true);
  });

  it("still detects leaving the window and excludes unrelated transparent corners", () => {
    expect(isPointInsideWidget({ ...card, x: -1, y: 306 })).toBe(false);
    expect(isPointInsideWidget({ ...card, x: 330, y: 100 })).toBe(false);
    expect(isPointInsideWidget({ ...card, x: 1, y: 1 })).toBe(false);
  });

  it("preserves the floating orb padding", () => {
    const orb = { width: 100, height: 100, scaleFactor: 1, expanded: false, sidebarDocked: false };
    expect(isPointInsideWidget({ ...orb, x: 50, y: 50 })).toBe(true);
    expect(isPointInsideWidget({ ...orb, x: 4, y: 50 })).toBe(false);
  });
});
