package de.keckskruemmel.kecksclient.hud;

import de.keckskruemmel.kecksclient.gui.Draw;
import de.keckskruemmel.kecksclient.module.Module;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;

import java.util.ArrayList;
import java.util.List;

public abstract class HudModule extends Module {
	private static final List<int[]> PLACED = new ArrayList<>();
	public double x, y;
	public int lastX, lastY, lastW, lastH;

	public static void beginFrame() {
		PLACED.clear();
	}

	private static int free(int px, int py, int sw, int sh) {
		for (int pass = 0; pass < PLACED.size(); pass++) {
			boolean moved = false;
			for (int[] r : PLACED) {
				if (px < r[0] + r[2] && px + sw > r[0] && py < r[1] + r[3] + 2 && py + sh > r[1]) {
					py = r[1] + r[3] + 2;
					moved = true;
				}
			}
			if (!moved) break;
		}
		return py;
	}

	protected HudModule(String id, String name, String description, boolean enabled, double x, double y) {
		super(id, name, description, Category.HUD, enabled);
		this.x = x;
		this.y = y;
	}

	protected boolean framed() {
		return true;
	}

	protected List<String> lines(Minecraft mc) {
		return List.of();
	}

	protected int contentWidth(Minecraft mc) {
		boolean pixel = Modules.STYLE.pixel.value;
		return lines(mc).stream().mapToInt(s -> Draw.width(s, pixel)).max().orElse(0);
	}

	protected int contentHeight(Minecraft mc) {
		return lines(mc).size() * 10 - 1;
	}

	protected void drawContent(GuiGraphics g, Minecraft mc, int x, int y) {
		HudStyle style = Modules.STYLE;
		int line = y;
		for (String s : lines(mc)) {
			Draw.string(g, s, x, line, style.color(), style.pixel.value, style.shadow.value);
			line += 10;
		}
	}

	public void render(GuiGraphics g, Minecraft mc, int screenW, int screenH) {
		HudStyle style = Modules.STYLE;
		float scale = (float) style.scale.value;
		if (contentWidth(mc) <= 0) return;
		int pad = framed() ? style.pad() : 0, left = framed() ? style.left() : 0;
		int w = contentWidth(mc) + pad + left;
		int h = contentHeight(mc) + pad * 2;
		if (w <= 0 || h <= 0) return;
		int sw = Math.round(w * scale), sh = Math.round(h * scale);
		int px = (int) Math.round(x * screenW), py = (int) Math.round(y * screenH);
		px = Math.max(0, Math.min(screenW - sw, px));
		py = Math.max(0, Math.min(screenH - sh, free(px, Math.max(0, py), sw, sh)));
		PLACED.add(new int[] {px, py, sw, sh});
		lastX = px;
		lastY = py;
		lastW = sw;
		lastH = sh;
		g.pose().pushMatrix();
		g.pose().translate(px, py);
		g.pose().scale(scale, scale);
		if (framed()) style.drawBox(g, w, h);
		drawContent(g, mc, left, pad);
		g.pose().popMatrix();
	}
}
