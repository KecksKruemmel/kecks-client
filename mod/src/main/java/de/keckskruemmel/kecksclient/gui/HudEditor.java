package de.keckskruemmel.kecksclient.gui;

import de.keckskruemmel.kecksclient.hud.HudModule;
import de.keckskruemmel.kecksclient.module.Module;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;

public final class HudEditor extends Screen {
	private static final int SNAP = 4;
	private HudModule dragging;
	private double offX, offY;

	public HudEditor() {
		super(Component.literal("HUD bearbeiten"));
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partial) {
		g.fill(0, 0, width, height, 0x40000000);
		for (int x = 0; x < width; x += 20) g.fill(x, 0, x + 1, height, 0x14FFFFFF);
		for (int y = 0; y < height; y += 20) g.fill(0, y, width, y + 1, 0x14FFFFFF);
	}

	private HudModule at(double mx, double my) {
		for (Module m : Modules.ALL) {
			if (m instanceof HudModule h && h.enabled && Draw.inside(mx, my, h.lastX, h.lastY, h.lastW, h.lastH)) return h;
		}
		return null;
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float partial) {
		super.render(g, mouseX, mouseY, partial);
		HudModule hot = dragging != null ? dragging : at(mouseX, mouseY);
		for (Module m : Modules.ALL) {
			if (!(m instanceof HudModule h) || !h.enabled) continue;
			g.renderOutline(h.lastX - 1, h.lastY - 1, h.lastW + 2, h.lastH + 2, h == hot ? Draw.accent() : 0x66F5EADB);
		}
		String hint = "Anzeigen ziehen zum Verschieben, Esc zurück";
		int tw = Draw.width(hint);
		Draw.box(g, (width - tw) / 2 - 8, height / 2 - 10, tw + 16, 20, Draw.PANEL());
		Draw.string(g, hint, (width - tw) / 2, height / 2 - 4, Draw.TEXT());
		if (hot != null) {
			int lx = Math.min(hot.lastX, width - Draw.width(hot.name) - 4);
			int ly = hot.lastY > 12 ? hot.lastY - 11 : hot.lastY + hot.lastH + 3;
			Draw.string(g, hot.name, lx, ly, Draw.accent(), false, true);
		}
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		HudModule h = at(event.x(), event.y());
		if (h == null || event.button() != 0) return super.mouseClicked(event, doubleClick);
		dragging = h;
		offX = event.x() - h.lastX;
		offY = event.y() - h.lastY;
		return true;
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (dragging == null) return super.mouseDragged(event, dx, dy);
		double nx = event.x() - offX, ny = event.y() - offY;
		if (nx < SNAP) nx = 0;
		if (ny < SNAP) ny = 0;
		if (nx + dragging.lastW > width - SNAP) nx = width - dragging.lastW;
		if (ny + dragging.lastH > height - SNAP) ny = height - dragging.lastH;
		dragging.x = Math.max(0, Math.min(1, nx / width));
		dragging.y = Math.max(0, Math.min(1, ny / height));
		return true;
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent event) {
		if (dragging != null) {
			dragging = null;
			Modules.save();
			return true;
		}
		return super.mouseReleased(event);
	}

	@Override
	public void onClose() {
		Modules.save();
		minecraft.setScreen(new ClickGui());
	}
}
