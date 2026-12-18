package de.keckskruemmel.kecksclient.hud;

import de.keckskruemmel.kecksclient.gui.Draw;
import de.keckskruemmel.kecksclient.module.Module;
import de.keckskruemmel.kecksclient.module.Setting;
import net.minecraft.client.gui.GuiGraphics;

public final class HudStyle extends Module {
	private static final int[] COLORS = {0xFFF5EADB, 0xFFE8A95B, 0xFFFFFFFF, 0xFF9CD07C, 0xFF7FB8F0, 0xFFF08CA0};

	public final Setting.Choice color = add(new Setting.Choice("color", "Textfarbe", 0, "Creme", "Teig", "Weiß", "Grün", "Blau", "Rosa"));
	public final Setting.Bool background = add(new Setting.Bool("background", "Hintergrund", true));
	public final Setting.Number opacity = add(new Setting.Number("opacity", "Deckkraft", 60, 10, 100, 5, " %"));
	public final Setting.Bool shadow = add(new Setting.Bool("shadow", "Textschatten", false));
	public final Setting.Bool pixel = add(new Setting.Bool("pixel", "Kecks-Pixelschrift", false));
	public final Setting.Choice fill = add(new Setting.Choice("fill", "Box-Farbe", 0, "Dunkel", "Schwarz", "Akzent", "Teig"));
	public final Setting.Choice shape = add(new Setting.Choice("shape", "Box-Form", 1, "Eckig", "Abgerundet", "Rund", "Pille"));
	public final Setting.Choice border = add(new Setting.Choice("border", "Rand", 0, "Kein", "Linie", "Akzent"));
	public final Setting.Bool bar = add(new Setting.Bool("bar", "Akzent-Leiste links", false));
	public final Setting.Number padding = add(new Setting.Number("padding", "Innenabstand", 3, 1, 8, 1, " px"));
	public final Setting.Number scale = add(new Setting.Number("scale", "Größe", 1, 0.5, 2, 0.25, "x"));

	public HudStyle() {
		super("hud_style", "HUD-Stil", "Farbe, Hintergrund und Größe aller Anzeigen", Category.CLIENT, true, false);
	}

	public int color() {
		return COLORS[color.index];
	}

	public int backgroundColor() {
		int alpha = (int) Math.round(opacity.value / 100 * 255);
		int rgb = switch (fill.index) {
			case 1 -> 0x000000;
			case 2 -> Draw.accent();
			case 3 -> 0x6B4A2B;
			default -> Draw.SIDE();
		};
		return (alpha << 24) | (rgb & 0xFFFFFF);
	}

	public int pad() {
		return background.value || border.index > 0 ? (int) padding.value : 0;
	}

	public int left() {
		return pad() + (bar.value ? 2 : 0);
	}

	private int radius(int h) {
		return switch (shape.index) {
			case 1 -> 1;
			case 2 -> Math.min(4, h / 2);
			case 3 -> Math.min(7, h / 2);
			default -> 0;
		};
	}

	private static int inset(int r, int row, int h) {
		int d = row < r ? r - row : row >= h - r ? row - (h - r) + 1 : 0;
		if (d == 0) return 0;
		double off = d - 0.5;
		return (int) Math.round(r - Math.sqrt(Math.max(0, r * r - off * off)));
	}

	public void drawBox(GuiGraphics g, int w, int h) {
		int r = radius(h);
		int bg = background.value ? backgroundColor() : 0;
		int line = border.index == 2 ? Draw.accent() : border.index == 1 ? 0xFF000000 | (Draw.LINE() & 0xFFFFFF) : 0;
		int accent = Draw.accent();
		for (int row = 0; row < h; row++) {
			int in = inset(r, row, h);
			int x0 = in, x1 = w - in;
			if (x1 <= x0) continue;
			if (line != 0) {
				int edge = Math.max(1, Math.max(row > 0 ? inset(r, row - 1, h) : in, row < h - 1 ? inset(r, row + 1, h) : in) - in);
				if (row == 0 || row == h - 1) {
					g.fill(x0, row, x1, row + 1, line);
					continue;
				}
				g.fill(x0, row, x0 + edge, row + 1, line);
				g.fill(x1 - edge, row, x1, row + 1, line);
				x0 += edge;
				x1 -= edge;
			}
			if (bar.value) {
				int bx = Math.max(x0, line != 0 ? x0 : in);
				g.fill(bx, row, Math.min(x1, bx + 2), row + 1, accent);
				x0 = bx + 2;
			}
			if (bg != 0 && x1 > x0) g.fill(x0, row, x1, row + 1, bg);
		}
	}
}
