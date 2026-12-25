package de.keckskruemmel.kecksclient.gui;

import de.keckskruemmel.kecksclient.KecksClient;
import de.keckskruemmel.kecksclient.module.Cosmetics;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.util.Util;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;

import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;

public final class CosmeticsScreen extends Screen {
	private static final int CARD_W = 78, CARD_H = 96;

	private record Hit(int x, int y, int w, int h, Runnable click) {
	}

	private final Screen parent;
	private final List<Hit> hits = new ArrayList<>();
	private double scroll;
	private int x0, y0, w, h;

	public CosmeticsScreen(Screen parent) {
		super(Component.literal("Kosmetik"));
		this.parent = parent;
	}

	@Override
	protected void init() {
		w = Math.min(width - 24, 470);
		h = Math.min(height - 24, 290);
		x0 = (width - w) / 2;
		y0 = (height - h) / 2;
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partial) {
		if (Modules.MENU.dim.value) g.fill(0, 0, width, height, 0x99000000);
		Draw.box(g, x0, y0, w, h, Draw.PANEL());
	}

	private void toggle(GuiGraphics g, String label, int right, int y, boolean on, Runnable click, int mx, int my) {
		int tw = Draw.width(label);
		Draw.string(g, label, right - 28 - tw, y + 4, Draw.MUTED());
		Draw.toggle(g, right - 20, y + 3, on);
		hits.add(new Hit(right - 28 - tw, y, tw + 32, 16, click));
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float partial) {
		super.render(g, mouseX, mouseY, partial);
		Cosmetics cos = Modules.COSMETICS;
		hits.clear();
		boolean backHot = Draw.inside(mouseX, mouseY, x0 + 8, y0 + 8, 16, 16);
		Draw.string(g, "<", x0 + 13, y0 + 12, backHot ? Draw.TEXT() : Draw.MUTED());
		hits.add(new Hit(x0 + 8, y0 + 8, 16, 16, this::onClose));
		Draw.string(g, "Kosmetik", x0 + 28, y0 + 12, Draw.TEXT(), Modules.MENU.pixelTitles.value, false);
		int right = x0 + w - 10;
		toggle(g, "An", right, y0 + 8, cos.enabled, () -> {
			cos.setEnabled(!cos.enabled);
			Modules.save();
		}, mouseX, mouseY);
		boolean folderHot = Draw.inside(mouseX, mouseY, x0 + w - 150, y0 + h - 19, 138, 14);
		String folder = "Ordner öffnen";
		Draw.string(g, folder, x0 + w - 12 - Draw.width(folder), y0 + h - 15, folderHot ? Draw.TEXT() : Draw.accent());
		hits.add(new Hit(x0 + w - 150, y0 + h - 19, 138, 14, () -> {
			try {
				Files.createDirectories(Cosmetics.FOLDER);
			} catch (Exception ignored) {
			}
			Util.getPlatform().openPath(Cosmetics.FOLDER);
		}));
		int top = y0 + 34, bottom = y0 + h - 24;
		List<Cosmetics.Item> capes = cos.items();
		String info = "";
		int cols = Math.max(1, (w - 20) / (CARD_W + 6));
		int rows = (capes.size() + 1 + cols - 1) / cols;
		int full = rows * (CARD_H + 6);
		scroll = Math.max(0, Math.min(scroll, Math.max(0, full - (bottom - top))));
		int gridTop = top + (info.isEmpty() ? 0 : 20);
		g.enableScissor(x0 + 8, gridTop, x0 + w - 8, bottom);
		for (int i = 0; i <= capes.size(); i++) {
			int cx = x0 + 12 + (i % cols) * (CARD_W + 6);
			int cy = gridTop - (int) scroll + (i / cols) * (CARD_H + 6);
			if (cy + CARD_H < gridTop || cy > bottom) continue;
			card(g, i == 0 ? null : capes.get(i - 1), cx, cy, mouseX, mouseY, gridTop, bottom);
		}
		g.disableScissor();
		Draw.string(g, "Eigene PNG-Capes, 64x32 oder größer", x0 + 12, y0 + h - 15, Draw.MUTED());
	}

	private void card(GuiGraphics g, Cosmetics.Item item, int x, int y, int mx, int my, int top, int bottom) {
		Cosmetics cos = Modules.COSMETICS;
		String id = item == null ? "" : item.id();
		boolean active = cos.selected().equals(id);
		boolean hot = Draw.inside(mx, my, x, y, CARD_W, CARD_H) && my >= top && my < bottom;
		Draw.box(g, x, y, CARD_W, CARD_H, active ? Draw.ROW_HOT() : hot ? Draw.ROW_HOT() : Draw.ROW());
		if (active) g.fill(x + 4, y + CARD_H - 3, x + CARD_W - 4, y + CARD_H - 1, Draw.accent());
		if (item != null) {
			Identifier tex = cos.texture(item.id());
			if (tex != null) {
				int k = cos.scale(item.id());
				g.blit(RenderPipelines.GUI_TEXTURED, tex, x + (CARD_W - 40) / 2, y + 8, (float) k, (float) k, 40, 64, 10 * k, 16 * k, 64 * k, 32 * k);
			}
		}
		String name = item == null ? "Keine" : item.name();
		Draw.string(g, name, x + (CARD_W - Draw.width(name)) / 2, y + 76, active ? Draw.TEXT() : Draw.MUTED());
		hits.add(new Hit(x, y, CARD_W, CARD_H, () -> {
			cos.select(id);
			if (!id.isEmpty() && !cos.enabled) cos.setEnabled(true);
			Modules.save();
		}));
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() == 0) {
			for (int i = hits.size() - 1; i >= 0; i--) {
				Hit hit = hits.get(i);
				if (Draw.inside(event.x(), event.y(), hit.x, hit.y, hit.w, hit.h)) {
					hit.click.run();
					return true;
				}
			}
		}
		return super.mouseClicked(event, doubleClick);
	}

	@Override
	public boolean mouseScrolled(double mx, double my, double horizontal, double vertical) {
		scroll -= vertical * 18;
		return true;
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		if (KecksClient.MENU.matches(event)) {
			onClose();
			return true;
		}
		return super.keyPressed(event);
	}

	@Override
	public void onClose() {
		minecraft.setScreen(parent);
	}
}
