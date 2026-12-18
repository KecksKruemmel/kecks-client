package de.keckskruemmel.kecksclient.gui;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.FontDescription;
import net.minecraft.resources.Identifier;

public final class Draw {
	private static final int[][] THEMES = {
		{0x100B08, 0x1C1511, 0x140F0B, 0x261C15, 0x31251B, 0x3D2D22, 0xF5EADB, 0xA6907B, 0x4A382B, 0x2B1709, 0xE8A95B},
		{0x070505, 0x151010, 0x0D0A09, 0x1E1714, 0x2A201B, 0x33281F, 0xF0E6DC, 0x97857A, 0x3B2E26, 0x1F0F05, 0xD98A4E},
		{0xEADFCD, 0xFFFAF2, 0xEADFCD, 0xF3EADC, 0xE6D9C5, 0xDCCDB6, 0x2A1C12, 0x7C6652, 0xCDBBA3, 0xFFFAF2, 0xC8742C},
		{0x0A0F0D, 0x111815, 0x0A0F0D, 0x1A2420, 0x23302B, 0x2B3A35, 0xE6F2EC, 0x8AA399, 0x2F403A, 0x0B2219, 0x7FD1B0},
		{0x0F0A0B, 0x181012, 0x0F0A0B, 0x24181C, 0x2F2025, 0x3B2830, 0xF5E6EA, 0xA88C94, 0x45303A, 0x2A0B14, 0xEE7A98},
		{0x0B0C0D, 0x141517, 0x0B0C0D, 0x1D1F22, 0x26292D, 0x2F3338, 0xECEEF1, 0x8C929A, 0x3A3F45, 0x2B1709, 0xE8A95B},
	};

	private static int[] theme() {
		return THEMES[Math.min(Modules.MENU.theme.index, THEMES.length - 1)];
	}

	private static int solid(int i) {
		return 0xFF000000 | theme()[i];
	}

	public static int themeAccent() {
		return solid(10);
	}

	public static int BG() {
		return 0xE6000000 | theme()[0];
	}

	public static int PANEL() {
		return ((int) Math.round(Modules.MENU.opacity.value / 100 * 255) << 24) | theme()[1];
	}

	public static int SIDE() {
		return solid(2);
	}

	public static int ROW() {
		return solid(3);
	}

	public static int ROW_HOT() {
		return solid(4);
	}

	public static int LINE() {
		return solid(5);
	}

	public static int TEXT() {
		return solid(6);
	}

	public static int MUTED() {
		return solid(7);
	}

	public static int OFF() {
		return solid(8);
	}

	public static int ON_ACCENT() {
		return Modules.MENU.accent.index == 0 ? solid(9) : 0xFF2B1709;
	}

	private static final FontDescription PIXEL = new FontDescription.Resource(Identifier.fromNamespaceAndPath("kecksclient", "pixel"));

	private static final String[] COOKIE = {
		"................",
		".....OOOOOO.....",
		"...OOLLLLLLOO...",
		"..OLLLLCCLLLLO..",
		".OLLLLLCCLLBBBO.",
		".OLCCLLLLLB.....",
		"OLLCCLLLLLB.....",
		"OLLLLLLCCLLB....",
		"OLLLLLLCCLLLBBBO",
		"OBLCLLLLLLLLLLBO",
		".OBLLLLLLCCLLBO.",
		".OBBLLCCLCCLBBO.",
		"..OBBLCCLLLBBO..",
		"...OOBBBBBBOO...",
		".....OOOOOO.....",
		"................",
	};

	private Draw() {
	}

	public static int accent() {
		return Modules.MENU.accent();
	}

	public static Font font() {
		return Minecraft.getInstance().font;
	}

	public static Component text(String s, boolean pixel) {
		Component c = Component.literal(Lang.tr(s));
		return pixel ? c.copy().withStyle(st -> st.withFont(PIXEL)) : c;
	}

	public static int width(String s, boolean pixel) {
		return font().width(text(s, pixel));
	}

	public static int width(String s) {
		return width(s, Modules.MENU.pixelAll.value);
	}

	public static void string(GuiGraphics g, String s, int x, int y, int color, boolean pixel, boolean shadow) {
		g.drawString(font(), text(s, pixel), x, y, color, shadow);
	}

	public static void string(GuiGraphics g, String s, int x, int y, int color) {
		string(g, s, x, y, color, Modules.MENU.pixelAll.value, false);
	}

	public static void title(GuiGraphics g, String s, int x, int y, int color) {
		string(g, s, x, y, color, true, false);
	}

	public static void box(GuiGraphics g, int x, int y, int w, int h, int color) {
		g.fill(x + 1, y, x + w - 1, y + h, color);
		g.fill(x, y + 1, x + 1, y + h - 1, color);
		g.fill(x + w - 1, y + 1, x + w, y + h - 1, color);
	}

	public static void pill(GuiGraphics g, int x, int y, int w, int h, int color) {
		g.fill(x + 2, y, x + w - 2, y + h, color);
		g.fill(x + 1, y + 1, x + w - 1, y + h - 1, color);
		g.fill(x, y + 2, x + w, y + h - 2, color);
	}

	public static void toggle(GuiGraphics g, int x, int y, boolean on) {
		pill(g, x, y, 20, 10, on ? accent() : OFF());
		int knob = on ? x + 11 : x + 1;
		pill(g, knob, y + 1, 8, 8, on ? ON_ACCENT() : MUTED());
	}

	public static void cookie(GuiGraphics g, int x, int y, int px) {
		for (int row = 0; row < 16; row++) {
			for (int col = 0; col < 16; col++) {
				int color = switch (COOKIE[row].charAt(col)) {
					case 'O' -> 0xFF7A4A24;
					case 'L' -> 0xFFE8A95B;
					case 'B' -> 0xFFC48440;
					case 'C' -> 0xFF4A2A18;
					default -> 0;
				};
				if (color != 0) g.fill(x + col * px, y + row * px, x + (col + 1) * px, y + (row + 1) * px, color);
			}
		}
	}

	public static boolean inside(double mx, double my, int x, int y, int w, int h) {
		return mx >= x && my >= y && mx < x + w && my < y + h;
	}
}
