package de.keckskruemmel.kecksclient.module;

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.fabricmc.loader.api.FabricLoader;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;
import java.util.stream.Stream;
import java.util.zip.GZIPInputStream;
import java.util.zip.GZIPOutputStream;

public final class Profiles {
	public static final Path FOLDER = FabricLoader.getInstance().getConfigDir().resolve("kecksclient").resolve("profiles");
	public static final String PREFIX = "KECKS1:";
	private static final int MAX_JSON = 256 * 1024;
	private static final Gson GSON = new Gson();

	private Profiles() {
	}

	public static String clean(String name) {
		String n = name.strip().replaceAll("[^\\p{L}\\p{N} _-]", "");
		return n.length() > 24 ? n.substring(0, 24).strip() : n;
	}

	public static List<String> list() {
		List<String> out = new ArrayList<>();
		if (!Files.isDirectory(FOLDER)) return out;
		try (Stream<Path> s = Files.list(FOLDER)) {
			s.map(p -> p.getFileName().toString()).filter(n -> n.endsWith(".json")).map(n -> n.substring(0, n.length() - 5)).sorted(String.CASE_INSENSITIVE_ORDER).forEach(out::add);
		} catch (Exception ignored) {
		}
		return out;
	}

	public static boolean save(String name) {
		String n = clean(name);
		if (n.isEmpty()) return false;
		try {
			Files.createDirectories(FOLDER);
			Files.writeString(FOLDER.resolve(n + ".json"), GSON.toJson(Modules.snapshot()), StandardCharsets.UTF_8);
			return true;
		} catch (Exception e) {
			return false;
		}
	}

	public static boolean load(String name) {
		try {
			JsonObject root = JsonParser.parseString(Files.readString(FOLDER.resolve(clean(name) + ".json"), StandardCharsets.UTF_8)).getAsJsonObject();
			Modules.apply(root, true);
			Modules.save();
			return true;
		} catch (Exception e) {
			return false;
		}
	}

	public static void delete(String name) {
		try {
			Files.deleteIfExists(FOLDER.resolve(clean(name) + ".json"));
		} catch (Exception ignored) {
		}
	}

	public static String export() {
		return encode(Modules.snapshot());
	}

	public static String encode(JsonObject root) {
		try {
			ByteArrayOutputStream bytes = new ByteArrayOutputStream();
			try (GZIPOutputStream gz = new GZIPOutputStream(bytes)) {
				gz.write(GSON.toJson(root).getBytes(StandardCharsets.UTF_8));
			}
			return PREFIX + Base64.getUrlEncoder().withoutPadding().encodeToString(bytes.toByteArray());
		} catch (Exception e) {
			throw new IllegalStateException(e);
		}
	}

	public static JsonObject decode(String code) {
		try {
			String c = code.strip();
			if (!c.startsWith(PREFIX)) return null;
			byte[] gz = Base64.getUrlDecoder().decode(c.substring(PREFIX.length()));
			ByteArrayOutputStream out = new ByteArrayOutputStream();
			try (GZIPInputStream in = new GZIPInputStream(new ByteArrayInputStream(gz))) {
				byte[] buf = new byte[8192];
				int n;
				while ((n = in.read(buf)) > 0) {
					if (out.size() + n > MAX_JSON) return null;
					out.write(buf, 0, n);
				}
			}
			JsonElement e = JsonParser.parseString(out.toString(StandardCharsets.UTF_8));
			return e.isJsonObject() && e.getAsJsonObject().has("modules") ? e.getAsJsonObject() : null;
		} catch (Exception e) {
			return null;
		}
	}

	public static boolean importCode(String code, String name) {
		JsonObject root = decode(code);
		if (root == null) return false;
		Modules.apply(root, true);
		Modules.save();
		return name.isEmpty() || save(name);
	}
}
