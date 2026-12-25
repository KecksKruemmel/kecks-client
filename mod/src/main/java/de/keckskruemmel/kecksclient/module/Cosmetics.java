package de.keckskruemmel.kecksclient.module;

import com.google.gson.Gson;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.mojang.blaze3d.platform.NativeImage;
import net.fabricmc.loader.api.FabricLoader;
import de.keckskruemmel.kecksclient.KecksClient;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.core.ClientAsset;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.player.PlayerSkin;

import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.stream.Stream;

public final class Cosmetics extends Module {
	private static final Gson GSON = new Gson();
	private static final Path FILE = FabricLoader.getInstance().getConfigDir().resolve("kecksclient-cosmetics.json");
	public static final Path FOLDER = FabricLoader.getInstance().getConfigDir().resolve("kecksclient").resolve("capes");
	private static final String[][] BUNDLED = {{"keks", "Keks"}, {"zartbitter", "Zartbitter"}, {"minzschoko", "Minzschoko"}, {"himbeere", "Himbeere"}, {"mitternacht", "Mitternacht"}};

	public record Item(String id, String name, boolean bundled) {
	}

	public final Setting.Choice wings = add(new Setting.Choice("wings", "Flügel", 0, "Keine", "Federn", "Fledermaus", "Flamme"));
	public final Setting.Choice wingColor = add(new Setting.Choice("wing_color", "Flügelfarbe", 0, "Weiß", "Akzent", "Rot", "Grün", "Aqua", "Gelb", "Pink"));
	public final Setting.Number size = add(new Setting.Number("wing_size", "Flügelgröße", 1, 0.6, 1.6, 0.1, "x"));
	public final Setting.Number flap = add(new Setting.Number("wing_flap", "Flügelschlag", 1, 0, 3, 0.5, "x"));
	public final Setting.Choice emote = add(new Setting.Choice("emote", "Emote (Taste V)", 0, "Winken", "Tanzen", "Jubeln"));
	public static final int EMOTE_TICKS = 64;
	private int emoteStart = Integer.MIN_VALUE;
	private int emoteKind;
	private final Map<String, Identifier> textures = new ConcurrentHashMap<>();
	private final Map<String, Integer> scales = new ConcurrentHashMap<>();
	private List<Item> items = List.of();
	private long scanned;
	private String cape = "";

	public Cosmetics() {
		super("cosmetics", "Kosmetik", "Capes für dich: mitgelieferte oder eigene PNG-Dateien. Nur du siehst sie", Category.VISUAL, false);
		load();
	}

	private void load() {
		try {
			if (!Files.exists(FILE)) return;
			JsonObject o = JsonParser.parseString(Files.readString(FILE, StandardCharsets.UTF_8)).getAsJsonObject();
			if (o.has("cape")) cape = o.get("cape").getAsString();
		} catch (Exception e) {
			org.slf4j.LoggerFactory.getLogger("kecksclient").warn("Cosmetics config unreadable", e);
		}
	}

	private void save() {
		JsonObject o = new JsonObject();
		o.addProperty("cape", cape);
		try {
			Files.createDirectories(FILE.getParent());
			Files.writeString(FILE, GSON.toJson(o), StandardCharsets.UTF_8);
		} catch (Exception e) {
			org.slf4j.LoggerFactory.getLogger("kecksclient").warn("Cosmetics config not saved", e);
		}
	}

	public List<Item> items() {
		long now = System.currentTimeMillis();
		if (now - scanned > 2000) {
			scanned = now;
			List<Item> out = new ArrayList<>();
			for (String[] b : BUNDLED) out.add(new Item(b[0], b[1], true));
			if (Files.isDirectory(FOLDER)) {
				try (Stream<Path> files = Files.list(FOLDER)) {
					files.filter(p -> p.getFileName().toString().toLowerCase().endsWith(".png")).sorted().forEach(p -> {
						String file = p.getFileName().toString();
						out.add(new Item("file:" + file, file.substring(0, file.length() - 4), false));
					});
				} catch (Exception ignored) {
				}
			}
			items = out;
		}
		return items;
	}

	public void startEmote(Minecraft mc) {
		if (mc.player == null) return;
		emoteStart = mc.player.tickCount;
		emoteKind = emote.index;
	}

	@Override
	public void tick(Minecraft mc) {
		if (mc.player == null) return;
		while (KecksClient.EMOTE.consumeClick()) {
			if (mc.screen == null) startEmote(mc);
		}
		if (emoteStart != Integer.MIN_VALUE && (mc.player.getDeltaMovement().horizontalDistanceSqr() > 0.004 || !mc.player.onGround())) emoteStart = Integer.MIN_VALUE;
	}

	public void applyEmote(PlayerModel model, float ageInTicks) {
		if (!enabled || mc().player == null || emoteStart == Integer.MIN_VALUE) return;
		float t = ageInTicks - emoteStart;
		if (t < 0 || t > EMOTE_TICKS) {
			if (t > EMOTE_TICKS) emoteStart = Integer.MIN_VALUE;
			return;
		}
		float w = Math.min(1f, Math.min(t / 5f, (EMOTE_TICKS - t) / 5f));
		float s = (float) Math.sin(t * (emoteKind == 2 ? 0.7f : 0.45f));
		switch (emoteKind) {
			case 0 -> {
				model.rightArm.xRot = -2.9f * w;
				model.rightArm.zRot = s * 0.5f * w;
				model.head.zRot = s * 0.05f * w;
			}
			case 1 -> {
				model.rightArm.xRot = -2.5f * w;
				model.leftArm.xRot = -2.5f * w;
				model.rightArm.zRot = (0.3f + s * 0.4f) * w;
				model.leftArm.zRot = -(0.3f - s * 0.4f) * w;
				model.body.zRot = s * 0.15f * w;
				model.body.yRot = s * 0.2f * w;
				model.head.zRot = -s * 0.1f * w;
				model.rightLeg.xRot = s * 0.5f * w;
				model.leftLeg.xRot = -s * 0.5f * w;
			}
			default -> {
				model.rightArm.xRot = (-2.8f + s * 0.35f) * w;
				model.leftArm.xRot = (-2.8f + s * 0.35f) * w;
				model.rightArm.zRot = 0.2f * w;
				model.leftArm.zRot = -0.2f * w;
				model.head.xRot -= 0.15f * w;
			}
		}
	}

	private static Minecraft mc() {
		return Minecraft.getInstance();
	}

	public int wingTint() {
		return Extras.color(wingColor);
	}

	public String selected() {
		return cape;
	}

	public void select(String id) {
		cape = id;
		save();
	}

	public int scale(String id) {
		texture(id);
		return scales.getOrDefault(id, 1);
	}

	public Identifier texture(String id) {
		Identifier have = textures.get(id);
		if (have != null) return have;
		if (scales.containsKey(id)) return null;
		scales.put(id, 1);
		try (InputStream in = open(id)) {
			if (in == null) return null;
			NativeImage image = NativeImage.read(in);
			int w = image.getWidth(), h = image.getHeight();
			if (w % 64 != 0 || h != w / 2 || w > 512) {
				image.close();
				return null;
			}
			Identifier tex = Identifier.fromNamespaceAndPath("kecksclient", "cape/" + Integer.toHexString(id.hashCode()));
			Minecraft.getInstance().getTextureManager().register(tex, new DynamicTexture(() -> "kecksclient cape", image));
			scales.put(id, w / 64);
			textures.put(id, tex);
			return tex;
		} catch (Exception e) {
			return null;
		}
	}

	private InputStream open(String id) throws Exception {
		if (id.startsWith("file:")) {
			Path p = FOLDER.resolve(id.substring(5)).normalize();
			if (!p.startsWith(FOLDER) || !Files.isRegularFile(p) || Files.size(p) > 1_048_576) return null;
			return Files.newInputStream(p);
		}
		return Cosmetics.class.getResourceAsStream("/assets/kecksclient/capes/" + id + ".png");
	}

	public PlayerSkin apply(UUID uuid, PlayerSkin skin) {
		Minecraft mc = Minecraft.getInstance();
		if (!enabled || cape.isEmpty() || mc.player == null || !uuid.equals(mc.player.getUUID())) return skin;
		Identifier tex = texture(cape);
		if (tex == null) return skin;
		ClientAsset.ResourceTexture asset = new ClientAsset.ResourceTexture(tex, tex);
		return new PlayerSkin(skin.body(), asset, asset, skin.model(), skin.secure());
	}
}
