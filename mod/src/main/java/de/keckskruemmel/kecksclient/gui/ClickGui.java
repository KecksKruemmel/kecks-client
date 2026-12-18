package de.keckskruemmel.kecksclient.gui;

import de.keckskruemmel.kecksclient.KecksClient;
import de.keckskruemmel.kecksclient.module.Module;
import de.keckskruemmel.kecksclient.module.Modules;
import de.keckskruemmel.kecksclient.module.Setting;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;

public final class ClickGui extends Screen {
	private static final int SIDE_W = 120;
	private static final int ROW_H = 28;
	private static final int SET_H = 18;

	private static Module.Category category = Module.Category.HUD;
	private static Module expanded;
	private static double scroll;

	private record Hit(int x, int y, int w, int h, Runnable click, Setting.Number slider) {
	}

	private final List<Hit> hits = new ArrayList<>();
	private final long opened = System.currentTimeMillis();
	private Setting.Number dragging;
	private int dragX;
	private int x0, y0, w, h;

	public ClickGui() {
		super(Component.literal("Kecks Client"));
	}

	public static ClickGui open(Module.Category c, Module expand) {
		category = c;
		expanded = expand;
		scroll = 0;
		return new ClickGui();
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partial) {
		if (Modules.MENU.dim.value) g.fill(0, 0, width, height, 0x99000000);
	}

	private void title(GuiGraphics g, String s, int x, int y, int color) {
		Draw.string(g, s, x, y, color, Modules.MENU.pixelTitles.value, false);
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float partial) {
		super.render(g, mouseX, mouseY, partial);
		hits.clear();
		w = Math.min(width - 24, 470);
		h = Math.min(height - 24, 290);
		x0 = (width - w) / 2;
		y0 = (height - h) / 2;
		float t = Modules.MENU.animate.value ? Math.min(1f, (System.currentTimeMillis() - opened) / 180f) : 1f;
		float e = 1 - (1 - t) * (1 - t) * (1 - t);
		g.pose().pushMatrix();
		g.pose().translate(0, (1 - e) * 12);
		Draw.box(g, x0, y0, w, h, Draw.PANEL());
		g.fill(x0 + 1, y0 + 1, x0 + SIDE_W, y0 + h - 1, Draw.SIDE());
		sidebar(g, mouseX, mouseY);
		content(g, mouseX, mouseY);
		g.pose().popMatrix();
	}

	private void sidebar(GuiGraphics g, int mx, int my) {
		Draw.cookie(g, x0 + 10, y0 + 10, 1);
		title(g, "Kecks", x0 + 31, y0 + 14, Draw.TEXT());
		title(g, "Client", x0 + 33 + Draw.width("Kecks", Modules.MENU.pixelTitles.value), y0 + 14, Draw.accent());
		int by = y0 + h - 44;
		Module.Category[] cats = Module.Category.values();
		int step = Math.max(14, Math.min(20, (by - 10 - (y0 + 40)) / (cats.length + 1)));
		int box = step - 2, text = (box - 8) / 2 + 1;
		int y = y0 + 40;
		for (Module.Category c : cats) {
			boolean active = c == category;
			boolean hot = Draw.inside(mx, my, x0 + 6, y, SIDE_W - 12, box);
			if (active || hot) Draw.box(g, x0 + 6, y, SIDE_W - 12, box, active ? Draw.ROW_HOT() : Draw.ROW());
			if (active) g.fill(x0 + 6, y + 3, x0 + 8, y + box - 3, Draw.accent());
			Draw.string(g, c.title, x0 + 14, y + text, active ? Draw.TEXT() : Draw.MUTED());
			long on = Modules.ALL.stream().filter(m -> m.category == c && m.toggleable && m.enabled).count();
			if (on > 0) {
				String n = String.valueOf(on);
				Draw.string(g, n, x0 + SIDE_W - 12 - Draw.width(n), y + text, Draw.MUTED());
			}
			Module.Category target = c;
			hits.add(new Hit(x0 + 6, y, SIDE_W - 12, box, () -> {
				category = target;
				scroll = 0;
			}, null));
			y += step;
		}
		g.fill(x0 + 12, y, x0 + SIDE_W - 12, y + 1, Draw.LINE());
		y += 3;
		boolean packHot = Draw.inside(mx, my, x0 + 6, y, SIDE_W - 12, box);
		if (packHot) Draw.box(g, x0 + 6, y, SIDE_W - 12, box, Draw.ROW());
		Draw.string(g, "Texturen", x0 + 14, y + text, packHot ? Draw.TEXT() : Draw.MUTED());
		hits.add(new Hit(x0 + 6, y, SIDE_W - 12, box, () -> minecraft.setScreen(new PackScreen(this)), null));
		boolean hot = Draw.inside(mx, my, x0 + 8, by, SIDE_W - 16, 18);
		Draw.box(g, x0 + 8, by, SIDE_W - 16, 18, Draw.accent());
		if (hot) Draw.box(g, x0 + 8, by, SIDE_W - 16, 18, 0x33FFFFFF);
		String edit = "HUD bearbeiten";
		Draw.string(g, edit, x0 + (SIDE_W - Draw.width(edit)) / 2, by + 5, Draw.ON_ACCENT());
		hits.add(new Hit(x0 + 8, by, SIDE_W - 16, 18, () -> minecraft.setScreen(new HudEditor()), null));
		Draw.string(g, "by Kecks_Krümmel", x0 + 10, y0 + h - 18, Draw.MUTED());
	}

	private void content(GuiGraphics g, int mx, int my) {
		int cx = x0 + SIDE_W + 10, cw = w - SIDE_W - 20;
		List<Module> list = Modules.ALL.stream().filter(m -> m.category == category).toList();
		title(g, category.title, cx, y0 + 13, Draw.TEXT());
		long on = list.stream().filter(m -> m.toggleable && m.enabled).count();
		long total = list.stream().filter(m -> m.toggleable).count();
		if (total > 0) {
			String count = on + " von " + total + " an";
			Draw.string(g, count, cx + cw - Draw.width(count), y0 + 13, Draw.MUTED());
		}
		int top = y0 + 32, bottom = y0 + h - 8;
		int full = 0;
		for (Module m : list) full += ROW_H + 4 + (m == expanded ? m.settings.size() * SET_H + 4 : 0);
		scroll = Math.max(0, Math.min(scroll, Math.max(0, full - (bottom - top))));
		g.enableScissor(cx, top, cx + cw, bottom);
		int y = top - (int) scroll;
		for (Module m : list) {
			y = module(g, m, cx, y, cw, mx, my, top, bottom);
		}
		g.disableScissor();
		if (full > bottom - top) {
			int bar = Math.max(16, (bottom - top) * (bottom - top) / full);
			int by = top + (int) ((bottom - top - bar) * (scroll / (full - (bottom - top))));
			g.fill(cx + cw + 4, by, cx + cw + 6, by + bar, Draw.LINE());
		}
	}

	private boolean visible(int y, int hh, int top, int bottom) {
		return y + hh > top && y < bottom;
	}

	private int module(GuiGraphics g, Module m, int x, int y, int cw, int mx, int my, int top, int bottom) {
		boolean open = m == expanded;
		int hh = ROW_H + (open ? m.settings.size() * SET_H + 4 : 0);
		boolean hot = Draw.inside(mx, my, x, y, cw, ROW_H) && my >= top && my < bottom;
		Draw.box(g, x, y, cw, hh, hot ? Draw.ROW_HOT() : Draw.ROW());
		Draw.string(g, m.name, x + 9, y + 6, m.enabled || !m.toggleable ? Draw.TEXT() : Draw.MUTED());
		String desc = font.plainSubstrByWidth(m.description, cw - 70);
		Draw.string(g, desc, x + 9, y + 17, Draw.MUTED());
		int right = x + cw - 8;
		if (m.toggleable) {
			Draw.toggle(g, right - 20, y + 9, m.enabled);
			if (visible(y, ROW_H, top, bottom)) hits.add(new Hit(right - 24, y + 4, 28, 20, () -> {
				m.setEnabled(!m.enabled);
				Modules.save();
			}, null));
			right -= 28;
		}
		if (!m.settings.isEmpty()) {
			chevron(g, right - 7, y + 12, open, hot);
			if (visible(y, ROW_H, top, bottom)) hits.add(new Hit(x, y, right - x + 2, ROW_H, () -> expanded = open ? null : m, null));
		}
		if (open) {
			int sy = y + ROW_H;
			g.fill(x + 8, sy - 1, x + cw - 8, sy, Draw.LINE());
			for (Setting s : m.settings) {
				if (visible(sy, SET_H, top, bottom)) setting(g, s, x + 14, sy + 2, cw - 22, mx, my);
				sy += SET_H;
			}
		}
		return y + hh + 4;
	}

	private void chevron(GuiGraphics g, int x, int y, boolean open, boolean hot) {
		int c = hot ? Draw.TEXT() : Draw.MUTED();
		for (int i = 0; i < 4; i++) {
			if (open) g.fill(x + i, y + 3 - i, x + 7 - i, y + 4 - i, c);
			else g.fill(x + i, y + i, x + 7 - i, y + i + 1, c);
		}
	}

	private void setting(GuiGraphics g, Setting s, int x, int y, int sw, int mx, int my) {
		Draw.string(g, s.name, x, y + 4, Draw.TEXT());
		int right = x + sw;
		if (s instanceof Setting.Bool b) {
			Draw.toggle(g, right - 20, y + 3, b.value);
			hits.add(new Hit(right - 24, y, 28, 16, () -> {
				b.value = !b.value;
				Modules.save();
			}, null));
		} else if (s instanceof Setting.Number n) {
			String text = n.text();
			int tw = Math.max(Draw.width(text), 28);
			Draw.string(g, text, right - Draw.width(text), y + 4, Draw.MUTED());
			int track = 96, tx = right - tw - 8 - track;
			g.fill(tx, y + 7, tx + track, y + 9, Draw.OFF());
			int fill = (int) Math.round(track * n.fraction());
			g.fill(tx, y + 7, tx + fill, y + 9, Draw.accent());
			boolean hot = Draw.inside(mx, my, tx - 3, y, track + 6, 16) || dragging == n;
			Draw.pill(g, tx + fill - 3, y + 3, 6, 10, hot ? Draw.TEXT() : Draw.accent());
			hits.add(new Hit(tx - 3, y, track + 6, 16, null, n));
			if (dragging == n) dragX = tx;
		} else if (s instanceof Setting.Choice c) {
			String text = c.text();
			int tw = Draw.width(text);
			int bx = right - tw - 24;
			boolean hot = Draw.inside(mx, my, bx, y, tw + 24, 16);
			Draw.box(g, bx, y, tw + 24, 16, hot ? Draw.ROW_HOT() : Draw.SIDE());
			Draw.string(g, "<", bx + 4, y + 4, Draw.MUTED());
			Draw.string(g, ">", right - 9, y + 4, Draw.MUTED());
			Draw.string(g, text, bx + 12, y + 4, Draw.accent());
			hits.add(new Hit(bx, y, (tw + 24) / 2, 16, () -> {
				c.cycle(-1);
				Modules.save();
			}, null));
			hits.add(new Hit(bx + (tw + 24) / 2, y, (tw + 24) - (tw + 24) / 2, 16, () -> {
				c.cycle(1);
				Modules.save();
			}, null));
		}
	}

	private void slide(Setting.Number n, double mouseX) {
		double f = Math.max(0, Math.min(1, (mouseX - dragX) / 96.0));
		n.set(n.min + f * (n.max - n.min));
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() != 0) return super.mouseClicked(event, doubleClick);
		for (int i = hits.size() - 1; i >= 0; i--) {
			Hit hit = hits.get(i);
			if (!Draw.inside(event.x(), event.y(), hit.x, hit.y, hit.w, hit.h)) continue;
			if (hit.slider != null) {
				dragging = hit.slider;
				dragX = hit.x + 3;
				slide(dragging, event.x());
			} else {
				hit.click.run();
			}
			return true;
		}
		return super.mouseClicked(event, doubleClick);
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (dragging != null) {
			slide(dragging, event.x());
			return true;
		}
		return super.mouseDragged(event, dx, dy);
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
	public void removed() {
		Modules.save();
	}
}
