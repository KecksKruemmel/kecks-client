package de.keckskruemmel.kecksclient.gui;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.SharedConstants;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import de.keckskruemmel.kecksclient.KecksClient;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.server.packs.repository.Pack;
import net.minecraft.server.packs.repository.PackRepository;

import java.io.InputStream;
import java.io.OutputStream;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.security.DigestInputStream;
import java.security.MessageDigest;
import java.time.Duration;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ConcurrentHashMap;

public final class PackScreen extends Screen {
	private static final String GAME = SharedConstants.getCurrentVersion().name();
	private static final HttpClient HTTP = HttpClient.newBuilder().followRedirects(HttpClient.Redirect.NORMAL).connectTimeout(Duration.ofSeconds(10)).build();
	private static final int ROW_H = 30;

	private record Result(String id, String title, String author, long downloads) {
	}

	private record Hit(int x, int y, int w, int h, Runnable click) {
	}

	private final Screen parent;
	private final List<Hit> hits = new ArrayList<>();
	private final Map<String, String> state = new ConcurrentHashMap<>();
	private final LinkedHashSet<String> selected = new LinkedHashSet<>();
	private final LinkedHashSet<String> before = new LinkedHashSet<>();
	private volatile List<Result> results = List.of();
	private volatile String status = "Lädt …";
	private EditBox search;
	private boolean discover = true;
	private long typed;
	private String searched;
	private int generation;
	private double scroll;
	private int x0, y0, w, h;

	public PackScreen(Screen parent) {
		super(Component.literal("Texturen"));
		this.parent = parent;
	}

	@Override
	protected void init() {
		w = Math.min(width - 24, 470);
		h = Math.min(height - 24, 290);
		x0 = (width - w) / 2;
		y0 = (height - h) / 2;
		if (before.isEmpty()) {
			before.addAll(minecraft.getResourcePackRepository().getSelectedIds());
			selected.addAll(before);
		}
		String query = search == null ? "" : search.getValue();
		search = new EditBox(font, x0 + 16, y0 + 39, w - 32, 10, Component.literal("Suche"));
		search.setBordered(false);
		search.setMaxLength(80);
		search.setValue(query);
		search.setTextColor(Draw.TEXT());
		search.setHint(Component.literal("Texturen auf Modrinth suchen").withColor(Draw.MUTED() & 0xFFFFFF));
		search.setResponder(q -> typed = System.currentTimeMillis());
		search.visible = discover;
		addRenderableWidget(search);
		if (searched == null) run("");
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void tick() {
		if (typed > 0 && System.currentTimeMillis() - typed > 350) {
			typed = 0;
			run(search.getValue().trim());
		}
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float partial) {
		if (Modules.MENU.dim.value) g.fill(0, 0, width, height, 0x99000000);
		Draw.box(g, x0, y0, w, h, Draw.PANEL());
		if (discover) Draw.box(g, x0 + 10, y0 + 33, w - 20, 20, Draw.ROW());
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float partial) {
		super.render(g, mouseX, mouseY, partial);
		hits.clear();
		header(g, mouseX, mouseY);
		int top = discover ? y0 + 60 : y0 + 34, bottom = y0 + h - 22;
		if (discover) discoverList(g, mouseX, mouseY, top, bottom);
		else installedList(g, mouseX, mouseY, top, bottom);
		String hint = changed() ? "Wird beim Schließen geladen" : "Esc oder Rechts-Shift schließt";
		Draw.string(g, hint, x0 + 12, y0 + h - 15, changed() ? Draw.accent() : Draw.MUTED());
		String credit = "Modrinth";
		Draw.string(g, credit, x0 + w - 12 - Draw.width(credit), y0 + h - 15, Draw.MUTED());
	}

	private void header(GuiGraphics g, int mx, int my) {
		boolean backHot = Draw.inside(mx, my, x0 + 8, y0 + 8, 16, 16);
		Draw.string(g, "<", x0 + 13, y0 + 12, backHot ? Draw.TEXT() : Draw.MUTED());
		hits.add(new Hit(x0 + 8, y0 + 8, 16, 16, this::onClose));
		Draw.string(g, "Texturen", x0 + 28, y0 + 12, Draw.TEXT(), Modules.MENU.pixelTitles.value, false);
		int x = x0 + w - 10;
		for (String label : new String[] {"Installiert", "Entdecken"}) {
			boolean active = discover == label.equals("Entdecken");
			int tw = Draw.width(label) + 14;
			x -= tw;
			boolean hot = Draw.inside(mx, my, x, y0 + 8, tw, 16);
			if (active) Draw.pill(g, x, y0 + 8, tw, 16, Draw.accent());
			else if (hot) Draw.pill(g, x, y0 + 8, tw, 16, Draw.ROW());
			Draw.string(g, label, x + 7, y0 + 12, active ? Draw.ON_ACCENT() : hot ? Draw.TEXT() : Draw.MUTED());
			boolean target = label.equals("Entdecken");
			hits.add(new Hit(x, y0 + 8, tw, 16, () -> {
				discover = target;
				search.visible = target;
				scroll = 0;
			}));
			x -= 4;
		}
	}

	private void discoverList(GuiGraphics g, int mx, int my, int top, int bottom) {
		List<Result> list = results;
		if (list.isEmpty()) {
			Draw.string(g, status, x0 + (w - Draw.width(status)) / 2, top + 30, Draw.MUTED());
			return;
		}
		int y = rows(list.size(), top, bottom);
		g.enableScissor(x0 + 10, top, x0 + w - 10, bottom);
		for (Result r : list) {
			if (y + ROW_H > top && y < bottom) row(g, r, y, mx, my, top, bottom);
			y += ROW_H + 3;
		}
		g.disableScissor();
	}

	private void row(GuiGraphics g, Result r, int y, int mx, int my, int top, int bottom) {
		int x = x0 + 10, rw = w - 20;
		boolean hot = Draw.inside(mx, my, x, y, rw, ROW_H) && my >= top && my < bottom;
		Draw.box(g, x, y, rw, ROW_H, hot ? Draw.ROW_HOT() : Draw.ROW());
		Draw.box(g, x + 6, y + 5, 20, 20, Draw.SIDE());
		String initial = r.title.isEmpty() ? "?" : r.title.substring(0, 1).toUpperCase(Locale.ROOT);
		Draw.string(g, initial, x + 16 - Draw.width(initial) / 2, y + 11, Draw.accent());
		String title = font.plainSubstrByWidth(r.title, rw - 120);
		Draw.string(g, title, x + 32, y + 6, Draw.TEXT());
		Draw.string(g, Lang.tr("von ") + r.author + ", " + count(r.downloads), x + 32, y + 18, Draw.MUTED());
		String st = state.get(r.id);
		String label = st == null ? "Installieren" : st;
		int bw = Draw.width(label) + 16, bx = x + rw - bw - 8, by = y + 7;
		boolean done = "Aktiv".equals(st);
		boolean busy = st != null && !done && !"Fehler".equals(st);
		boolean bhot = Draw.inside(mx, my, bx, by, bw, 16) && my >= top && my < bottom;
		int fill = done || busy ? Draw.SIDE() : Draw.accent();
		Draw.pill(g, bx, by, bw, 16, fill);
		if (bhot && !done && !busy) Draw.pill(g, bx, by, bw, 16, 0x33FFFFFF);
		Draw.string(g, label, bx + 8, by + 4, done ? Draw.accent() : busy ? Draw.MUTED() : Draw.ON_ACCENT());
		if (!done && !busy && my >= top && my < bottom) hits.add(new Hit(bx, by, bw, 16, () -> download(r)));
	}

	private void installedList(GuiGraphics g, int mx, int my, int top, int bottom) {
		PackRepository repo = minecraft.getResourcePackRepository();
		List<Pack> packs = repo.getAvailablePacks().stream().filter(p -> !p.isRequired() && p.getId().startsWith("file/")).toList();
		if (packs.isEmpty()) {
			String text = "Noch keine eigenen Texturen. Unter Entdecken findest du welche.";
			Draw.string(g, text, x0 + (w - Draw.width(text)) / 2, top + 30, Draw.MUTED());
			return;
		}
		int y = rows(packs.size(), top, bottom);
		int x = x0 + 10, rw = w - 20;
		g.enableScissor(x, top, x + rw, bottom);
		for (Pack p : packs) {
			if (y + ROW_H > top && y < bottom) {
				boolean on = selected.contains(p.getId());
				boolean hot = Draw.inside(mx, my, x, y, rw, ROW_H) && my >= top && my < bottom;
				Draw.box(g, x, y, rw, ROW_H, hot ? Draw.ROW_HOT() : Draw.ROW());
				Draw.string(g, font.plainSubstrByWidth(p.getTitle().getString(), rw - 60), x + 10, y + 6, on ? Draw.TEXT() : Draw.MUTED());
				Draw.string(g, font.plainSubstrByWidth(p.getDescription().getString(), rw - 60), x + 10, y + 18, Draw.MUTED());
				Draw.toggle(g, x + rw - 28, y + 10, on);
				String id = p.getId();
				if (my >= top && my < bottom) hits.add(new Hit(x, y, rw, ROW_H, () -> {
					if (!selected.remove(id)) selected.add(id);
				}));
			}
			y += ROW_H + 3;
		}
		g.disableScissor();
	}

	private int rows(int count, int top, int bottom) {
		int full = count * (ROW_H + 3);
		scroll = Math.max(0, Math.min(scroll, Math.max(0, full - (bottom - top))));
		return top - (int) scroll;
	}

	private boolean changed() {
		return !new ArrayList<>(selected).equals(new ArrayList<>(before));
	}

	private void run(String query) {
		searched = query;
		int id = ++generation;
		status = "Lädt …";
		results = List.of();
		CompletableFuture.supplyAsync(() -> {
			String url = "https://api.modrinth.com/v2/search?limit=40&index=" + (query.isEmpty() ? "downloads" : "relevance")
				+ "&query=" + enc(query) + "&facets=" + enc("[[\"project_type:resourcepack\"]]");
			List<Result> list = new ArrayList<>();
			for (JsonElement e : JsonParser.parseString(get(url)).getAsJsonObject().getAsJsonArray("hits")) {
				JsonObject o = e.getAsJsonObject();
				list.add(new Result(o.get("project_id").getAsString(), o.get("title").getAsString(), o.get("author").getAsString(), o.get("downloads").getAsLong()));
			}
			return list;
		}).whenComplete((list, error) -> minecraft.execute(() -> {
			if (id != generation) return;
			results = list == null ? List.of() : list;
			status = error != null ? "Modrinth antwortet gerade nicht" : query.isEmpty() ? "Nichts gefunden" : Lang.tr("Keine Treffer für") + " „" + query + "“";
		}));
	}

	private void download(Result r) {
		state.put(r.id, "Lädt …");
		Path dir = minecraft.getResourcePackDirectory();
		CompletableFuture.supplyAsync(() -> {
			JsonArray versions = JsonParser.parseString(get("https://api.modrinth.com/v2/project/" + enc(r.id) + "/version?game_versions=" + enc("[\"" + GAME + "\"]"))).getAsJsonArray();
			if (versions.isEmpty()) versions = JsonParser.parseString(get("https://api.modrinth.com/v2/project/" + enc(r.id) + "/version")).getAsJsonArray();
			if (versions.isEmpty()) throw new IllegalStateException("no version");
			JsonArray files = versions.get(0).getAsJsonObject().getAsJsonArray("files");
			JsonObject file = files.get(0).getAsJsonObject();
			for (JsonElement f : files) if (f.getAsJsonObject().get("primary").getAsBoolean()) file = f.getAsJsonObject();
			String url = file.get("url").getAsString();
			String sha1 = file.getAsJsonObject("hashes").get("sha1").getAsString();
			String name = file.get("filename").getAsString().replaceAll("[^A-Za-z0-9._+() -]", "_");
			if (!url.startsWith("https://cdn.modrinth.com/") || !name.toLowerCase(Locale.ROOT).endsWith(".zip") || name.startsWith(".")) throw new IllegalStateException("bad file");
			try {
				Files.createDirectories(dir);
				Path part = dir.resolve(name + ".part");
				int status = HTTP.send(request(url), HttpResponse.BodyHandlers.ofFile(part)).statusCode();
				if (status != 200 || !sha1.equalsIgnoreCase(sha1(part))) {
					Files.delete(part);
					throw new IllegalStateException("bad download, HTTP " + status);
				}
				Files.move(part, dir.resolve(name), StandardCopyOption.REPLACE_EXISTING);
			} catch (Exception e) {
				throw new IllegalStateException(e);
			}
			return "file/" + name;
		}).whenComplete((id, error) -> minecraft.execute(() -> {
			if (error != null) {
				state.put(r.id, "Fehler");
				return;
			}
			minecraft.getResourcePackRepository().reload();
			selected.add(id);
			state.put(r.id, "Aktiv");
		}));
	}

	private static String sha1(Path file) throws Exception {
		MessageDigest digest = MessageDigest.getInstance("SHA-1");
		try (InputStream in = new DigestInputStream(Files.newInputStream(file), digest)) {
			in.transferTo(OutputStream.nullOutputStream());
		}
		return HexFormat.of().formatHex(digest.digest());
	}

	private static HttpRequest request(String url) {
		return HttpRequest.newBuilder(URI.create(url)).timeout(Duration.ofSeconds(60)).header("User-Agent", "KecksClient/1.0").build();
	}

	private static String get(String url) {
		try {
			HttpResponse<String> response = HTTP.send(request(url), HttpResponse.BodyHandlers.ofString());
			if (response.statusCode() != 200) throw new IllegalStateException("HTTP " + response.statusCode());
			return response.body();
		} catch (Exception e) {
			throw new IllegalStateException(e);
		}
	}

	private static String enc(String s) {
		return URLEncoder.encode(s, StandardCharsets.UTF_8);
	}

	private static String count(long n) {
		if (n >= 1_000_000) return String.format(Locale.GERMANY, "%.1f", n / 1e6) + Lang.tr(" Mio.");
		if (n >= 1_000) return (n / 1000) + Lang.tr(" Tsd.");
		return String.valueOf(n);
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
		if (KecksClient.MENU.matches(event) && !search.isFocused()) {
			onClose();
			return true;
		}
		return super.keyPressed(event);
	}

	@Override
	public void onClose() {
		if (changed()) {
			PackRepository repo = minecraft.getResourcePackRepository();
			repo.reload();
			List<String> ids = new ArrayList<>(selected.stream().filter(repo::isAvailable).toList());
			repo.setSelected(ids);
			minecraft.options.updateResourcePacks(repo);
		}
		minecraft.setScreen(parent);
	}
}
