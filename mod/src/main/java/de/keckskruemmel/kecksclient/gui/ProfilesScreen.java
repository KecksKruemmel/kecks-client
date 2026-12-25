package de.keckskruemmel.kecksclient.gui;

import de.keckskruemmel.kecksclient.KecksClient;
import de.keckskruemmel.kecksclient.module.Modules;
import de.keckskruemmel.kecksclient.module.Profiles;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Util;

import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;

public final class ProfilesScreen extends Screen {
	private static final int ROW_H = 20;

	private record Hit(int x, int y, int w, int h, Runnable click) {
	}

	private final Screen parent;
	private final List<Hit> hits = new ArrayList<>();
	private double scroll;
	private int x0, y0, w, h;
	private String name = "";
	private String status = "";
	private String pendingDelete = "";

	public ProfilesScreen(Screen parent) {
		super(Component.literal("Profile"));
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

	public void setName(String n) {
		name = n;
	}

	private void button(GuiGraphics g, String label, int x, int y, int bw, boolean primary, int mx, int my, Runnable click) {
		boolean hot = Draw.inside(mx, my, x, y, bw, 18);
		Draw.box(g, x, y, bw, 18, primary ? Draw.accent() : hot ? Draw.ROW_HOT() : Draw.ROW());
		if (primary && hot) Draw.box(g, x, y, bw, 18, 0x33FFFFFF);
		String t = Lang.tr(label);
		Draw.string(g, label, x + (bw - Draw.width(t)) / 2, y + 5, primary ? Draw.ON_ACCENT() : hot ? Draw.TEXT() : Draw.MUTED());
		hits.add(new Hit(x, y, bw, 18, click));
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float partial) {
		super.render(g, mouseX, mouseY, partial);
		Lang.refresh();
		hits.clear();
		boolean backHot = Draw.inside(mouseX, mouseY, x0 + 8, y0 + 8, 16, 16);
		Draw.string(g, "<", x0 + 13, y0 + 12, backHot ? Draw.TEXT() : Draw.MUTED());
		hits.add(new Hit(x0 + 8, y0 + 8, 16, 16, this::onClose));
		Draw.string(g, "Profile", x0 + 28, y0 + 12, Draw.TEXT(), Modules.MENU.pixelTitles.value, false);
		if (!status.isEmpty()) {
			String s = Lang.tr(status);
			Draw.string(g, status, x0 + w - 12 - Draw.width(s), y0 + 12, Draw.accent());
		}
		int top = y0 + 34, bottom = y0 + h - 62;
		List<String> names = Profiles.list();
		if (names.isEmpty()) {
			Draw.string(g, "Noch keine Profile gespeichert", x0 + 14, top + 6, Draw.MUTED());
		}
		int full = names.size() * (ROW_H + 3);
		scroll = Math.max(0, Math.min(scroll, Math.max(0, full - (bottom - top))));
		g.enableScissor(x0 + 8, top, x0 + w - 8, bottom);
		for (int i = 0; i < names.size(); i++) {
			int y = top - (int) scroll + i * (ROW_H + 3);
			if (y + ROW_H < top || y > bottom) continue;
			row(g, names.get(i), x0 + 12, y, w - 24, mouseX, mouseY, top, bottom);
		}
		g.disableScissor();
		int by = y0 + h - 54;
		g.fill(x0 + 12, by - 4, x0 + w - 12, by - 3, Draw.LINE());
		int fw = Math.min(190, w - 140);
		boolean fieldHot = Draw.inside(mouseX, mouseY, x0 + 12, by, fw, 18);
		Draw.box(g, x0 + 12, by, fw, 18, fieldHot ? Draw.ROW_HOT() : Draw.ROW());
		boolean caret = (System.currentTimeMillis() / 500) % 2 == 0;
		if (name.isEmpty()) Draw.string(g, "Profilname", x0 + 20, by + 5, Draw.MUTED());
		else Draw.string(g, name, x0 + 20, by + 5, Draw.TEXT());
		if (caret) {
			int cx = x0 + 20 + (name.isEmpty() ? 0 : Draw.width(name));
			g.fill(cx, by + 3, cx + 1, by + 15, Draw.accent());
		}
		button(g, "Speichern", x0 + 18 + fw, by, 100, true, mouseX, mouseY, this::saveCurrent);
		int by2 = by + 24;
		button(g, "Code kopieren", x0 + 12, by2, 104, false, mouseX, mouseY, () -> {
			minecraft.keyboardHandler.setClipboard(Profiles.export());
			status = "Code kopiert";
		});
		button(g, "Code einfügen", x0 + 120, by2, 104, false, mouseX, mouseY, this::importClipboard);
		button(g, "Ordner öffnen", x0 + w - 116, by2, 104, false, mouseX, mouseY, () -> {
			try {
				Files.createDirectories(Profiles.FOLDER);
			} catch (Exception ignored) {
			}
			Util.getPlatform().openPath(Profiles.FOLDER);
		});
	}

	private void saveCurrent() {
		String n = Profiles.clean(name);
		if (n.isEmpty()) {
			status = "Name fehlt";
			return;
		}
		status = Profiles.save(n) ? "Gespeichert" : "Fehler";
		name = n;
	}

	private void importClipboard() {
		String code = minecraft.keyboardHandler.getClipboard();
		if (Profiles.importCode(code == null ? "" : code, Profiles.clean(name))) status = "Importiert";
		else status = "Code ungültig";
	}

	private void row(GuiGraphics g, String n, int x, int y, int rw, int mx, int my, int top, int bottom) {
		boolean inView = my >= top && my < bottom;
		boolean hot = inView && Draw.inside(mx, my, x, y, rw, ROW_H);
		Draw.box(g, x, y, rw, ROW_H, hot ? Draw.ROW_HOT() : Draw.ROW());
		Draw.string(g, n, x + 8, y + 6, hot ? Draw.TEXT() : Draw.MUTED());
		boolean confirm = n.equals(pendingDelete);
		String del = confirm ? "Löschen?" : "x";
		int dw = Draw.width(Lang.tr(del)) + 12;
		boolean delHot = inView && Draw.inside(mx, my, x + rw - dw, y, dw, ROW_H);
		Draw.string(g, del, x + rw - dw + 6, y + 6, confirm ? 0xFFFF6060 : delHot ? Draw.TEXT() : Draw.MUTED());
		String load = "Laden";
		if (hot && !delHot) Draw.string(g, load, x + rw - dw - 8 - Draw.width(Lang.tr(load)), y + 6, Draw.accent());
		if (y + ROW_H > top && y < bottom) {
			hits.add(new Hit(x + rw - dw, Math.max(y, top), dw, ROW_H, () -> {
				if (n.equals(pendingDelete)) {
					Profiles.delete(n);
					pendingDelete = "";
					status = "Gelöscht";
				} else pendingDelete = n;
			}));
			hits.add(new Hit(x, Math.max(y, top), rw - dw, ROW_H, () -> {
				pendingDelete = "";
				name = n;
				status = Profiles.load(n) ? "Geladen" : "Fehler";
			}));
		}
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
	public boolean charTyped(CharacterEvent event) {
		if (!Character.isISOControl(event.codepoint()) && name.length() < 24) {
			name += event.codepointAsString();
			return true;
		}
		return super.charTyped(event);
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		if (event.key() == 259 && !name.isEmpty()) {
			name = name.substring(0, name.length() - 1);
			return true;
		}
		if (event.key() == 257 || event.key() == 335) {
			saveCurrent();
			return true;
		}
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
