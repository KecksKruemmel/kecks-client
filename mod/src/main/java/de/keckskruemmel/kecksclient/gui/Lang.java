package de.keckskruemmel.kecksclient.gui;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;

import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

public final class Lang {
	public static final String[] CODES = {"auto", "de", "en", "fr", "es", "pl", "tr"};
	private static final Map<String, String> TABLE = new HashMap<>();
	private static String loaded = "de";

	private Lang() {
	}

	private static String wanted() {
		int i = Modules.MENU.language.index;
		if (i > 0) return CODES[i];
		String code = Minecraft.getInstance().options.languageCode;
		String lang = code == null || code.length() < 2 ? "en" : code.substring(0, 2).toLowerCase(java.util.Locale.ROOT);
		for (String c : CODES) if (c.equals(lang)) return lang;
		return "en";
	}

	public static void refresh() {
		String lang = wanted();
		if (lang.equals(loaded)) return;
		loaded = lang;
		TABLE.clear();
		if (lang.equals("de")) return;
		try (InputStream in = Lang.class.getResourceAsStream("/assets/kecksclient/i18n/" + lang + ".json")) {
			if (in == null) return;
			JsonObject o = JsonParser.parseReader(new InputStreamReader(in, StandardCharsets.UTF_8)).getAsJsonObject();
			o.entrySet().forEach(e -> TABLE.put(e.getKey(), e.getValue().getAsString()));
		} catch (Exception e) {
			org.slf4j.LoggerFactory.getLogger("kecksclient").warn("Language file unreadable", e);
		}
	}

	public static String tr(String s) {
		if (TABLE.isEmpty()) return s;
		String t = TABLE.get(s);
		if (t != null) return t;
		String core = s.strip();
		if (core.length() == s.length() || core.isEmpty()) return s;
		t = TABLE.get(core);
		if (t == null) return s;
		int start = s.indexOf(core.charAt(0));
		return s.substring(0, start) + t + s.substring(start + core.length());
	}

	public static String tr(String s, Object... args) {
		String t = tr(s);
		for (int i = 0; i < args.length; i++) t = t.replace("{" + i + "}", String.valueOf(args[i]));
		return t;
	}
}
