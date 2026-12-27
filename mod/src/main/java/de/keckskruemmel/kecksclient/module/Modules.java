package de.keckskruemmel.kecksclient.module;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import de.keckskruemmel.kecksclient.hud.ExtraHud;
import de.keckskruemmel.kecksclient.hud.HudElements;
import de.keckskruemmel.kecksclient.hud.HudModule;
import de.keckskruemmel.kecksclient.hud.HudStyle;
import de.keckskruemmel.kecksclient.hud.MoreHud;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.List;

public final class Modules {
	public static final HudStyle STYLE = new HudStyle();
	public static final Features.Menu MENU = new Features.Menu();
	public static final Features.Zoom ZOOM = new Features.Zoom();
	public static final Features.Fullbright FULLBRIGHT = new Features.Fullbright();
	public static final Features.NoHurtCam NO_HURT_CAM = new Features.NoHurtCam();
	public static final Features.LowFire LOW_FIRE = new Features.LowFire();
	public static final Features.NoRain NO_RAIN = new Features.NoRain();
	public static final Features.Nametag NAMETAG = new Features.Nametag();
	public static final Extras.Crosshair CROSSHAIR = new Extras.Crosshair();
	public static final Extras.TargetOutline TARGET_OUTLINE = new Extras.TargetOutline();
	public static final Extras.PingNumbers PING_NUMBERS = new Extras.PingNumbers();
	public static final Extras.TotemPops TOTEM_POPS = new Extras.TotemPops();
	public static final Extras.FoodInfo FOOD_INFO = new Extras.FoodInfo();
	public static final Extras.DayTime DAY_TIME = new Extras.DayTime();
	public static final Extras.Particles PARTICLES = new Extras.Particles();
	public static final Extras.BackgroundFps BACKGROUND_FPS = new Extras.BackgroundFps();
	public static final Extras.EntityDistance ENTITY_DISTANCE = new Extras.EntityDistance();
	public static final Extras.NoTotemAnimation NO_TOTEM_ANIM = new Extras.NoTotemAnimation();
	public static final Extras.HitSound HIT_SOUND = new Extras.HitSound();
	public static final Extras.HitParticles HIT_PARTICLES = new Extras.HitParticles();
	public static final Extras.LowHealth LOW_HEALTH = new Extras.LowHealth();
	public static final Visuals.ChunkBorders CHUNK_BORDERS = new Visuals.ChunkBorders();
	public static final Visuals.NickHider NICK_HIDER = new Visuals.NickHider();
	public static final Visuals.OutlineColor BLOCK_OUTLINE = new Visuals.OutlineColor();
	public static final Visuals.ItemPhysics ITEM_PHYSICS = new Visuals.ItemPhysics();
	public static final Visuals.DamageNumbers DAMAGE_NUMBERS = new Visuals.DamageNumbers();
	public static final DiscordPresence DISCORD = new DiscordPresence();
	public static final Extras.MenuFps MENU_FPS = new Extras.MenuFps();
	public static final Extras.NoClouds NO_CLOUDS = new Extras.NoClouds();
	public static final Extras.NoShadows NO_SHADOWS = new Extras.NoShadows();
	public static final Extras.NoBreakParticles NO_BREAK_PARTICLES = new Extras.NoBreakParticles();
	public static final Extras.BlockEntityDistance BLOCK_ENTITY_DISTANCE = new Extras.BlockEntityDistance();
	public static final Extras.NoVignette NO_VIGNETTE = new Extras.NoVignette();
	public static final Extras.KillEffect KILL_EFFECT = new Extras.KillEffect();
	public static final Extras.CritIndicator CRIT_INDICATOR = new Extras.CritIndicator();
	public static final Extras.ItemView ITEM_VIEW = new Extras.ItemView();
	public static final Extras.SwingSpeed SWING_SPEED = new Extras.SwingSpeed();
	public static final Extras.AutoGg AUTO_GG = new Extras.AutoGg();
	public static final Extras.ClearView CLEAR_VIEW = new Extras.ClearView();
	public static final Extras.Scoreboard SCOREBOARD = new Extras.Scoreboard();
	public static final Tools.Hitboxes HITBOXES = new Tools.Hitboxes();
	public static final Tools.ChatTime CHAT_TIME = new Tools.ChatTime();
	public static final Tools.NoToasts NO_TOASTS = new Tools.NoToasts();
	public static final Tools.NoPumpkin NO_PUMPKIN = new Tools.NoPumpkin();
	public static final Tools.NoWater NO_WATER = new Tools.NoWater();
	public static final Tools.FixedFov FIXED_FOV = new Tools.FixedFov();
	public static final Tools.Freelook FREELOOK = new Tools.Freelook();
	public static final Cosmetics COSMETICS = new Cosmetics();
	public static final Tools.DurabilityTip DURABILITY_TIP = new Tools.DurabilityTip();

	public static final List<Module> ALL = List.of(
		new HudElements.Fps(),
		new HudElements.Cps(),
		new HudElements.Coords(),
		new HudElements.Direction(),
		new HudElements.Keystrokes(),
		new HudElements.Armor(),
		new HudElements.Ping(),
		new HudElements.Clock(),
		new HudElements.Speed(),
		new HudElements.Server(),
		new HudElements.Day(),
		new HudElements.Biome(),
		new MoreHud.Effects(),
		new MoreHud.LookInfo(),
		new MoreHud.Totems(),
		new MoreHud.Combo(),
		new MoreHud.Reach(),
		new MoreHud.Saturation(),
		new MoreHud.Durability(),
		new MoreHud.Mount(),
		new MoreHud.BowCharge(),
		new MoreHud.Cooldowns(),
		new MoreHud.Supplies(),
		new MoreHud.Opponent(),
		new MoreHud.TargetHud(),
		new MoreHud.Kills(),
		new MoreHud.SprintStatus(),
		new ExtraHud.Memory(),
		new ExtraHud.Session(),
		new ExtraHud.Health(),
		new ExtraHud.ItemCount(),
		new ExtraHud.Light(),
		new ExtraHud.Inventory(),
		CROSSHAIR,
		TARGET_OUTLINE,
		PING_NUMBERS,
		TOTEM_POPS,
		NO_TOTEM_ANIM,
		HIT_SOUND,
		HIT_PARTICLES,
		LOW_HEALTH,
		new Extras.ArmorWarning(),
		KILL_EFFECT,
		CRIT_INDICATOR,
		ITEM_VIEW,
		SWING_SPEED,
		AUTO_GG,
		CLEAR_VIEW,
		SCOREBOARD,
		HITBOXES,
		new Extras.Combat(),
		FOOD_INFO,
		new Extras.DeathPoint(),
		DAY_TIME,
		PARTICLES,
		BACKGROUND_FPS,
		ENTITY_DISTANCE,
		MENU_FPS,
		NO_CLOUDS,
		NO_SHADOWS,
		NO_BREAK_PARTICLES,
		BLOCK_ENTITY_DISTANCE,
		NO_VIGNETTE,
		NO_PUMPKIN,
		NO_WATER,
		FIXED_FOV,
		NO_TOASTS,
		CHAT_TIME,
		FREELOOK,
		DURABILITY_TIP,
		COSMETICS,
		CHUNK_BORDERS,
		NICK_HIDER,
		BLOCK_OUTLINE,
		ITEM_PHYSICS,
		DAMAGE_NUMBERS,
		DISCORD,
		new Features.AutoSprint(),
		new Features.ToggleSneak(),
		ZOOM,
		FULLBRIGHT,
		NO_HURT_CAM,
		LOW_FIRE,
		NO_RAIN,
		NAMETAG,
		STYLE,
		MENU
	);

	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final Path FILE = FabricLoader.getInstance().getConfigDir().resolve("kecksclient.json");

	public static boolean savingOptions;

	private Modules() {
	}

	public static void tick(Minecraft mc) {
		for (Module m : ALL) if (m.enabled) m.tick(mc);
	}

	public static void load() {
		if (!Files.exists(FILE)) return;
		try {
			apply(JsonParser.parseString(Files.readString(FILE, StandardCharsets.UTF_8)).getAsJsonObject(), false);
		} catch (Exception e) {
			org.slf4j.LoggerFactory.getLogger("kecksclient").warn("Config unreadable, using defaults", e);
		}
	}

	public static void apply(JsonObject root, boolean live) {
		JsonObject modules = root.getAsJsonObject("modules");
		if (modules == null) return;
		for (Module m : ALL) {
			JsonElement e = modules.get(m.id);
			if (e == null || !e.isJsonObject()) continue;
			JsonObject o = e.getAsJsonObject();
			try {
				if (m.toggleable && o.has("enabled")) {
					boolean on = o.get("enabled").getAsBoolean();
					if (live) m.setEnabled(on);
					else m.enabled = on;
				}
				if (m instanceof HudModule h && o.has("x") && o.has("y")) {
					h.x = clamp(o.get("x").getAsDouble());
					h.y = clamp(o.get("y").getAsDouble());
				}
				JsonObject settings = o.getAsJsonObject("settings");
				if (settings != null) for (Setting s : m.settings) if (settings.has(s.id)) s.load(settings.get(s.id));
			} catch (RuntimeException ignored) {
			}
		}
	}

	private static double clamp(double v) {
		return Math.max(0, Math.min(1, v));
	}

	public static JsonObject snapshot() {
		JsonObject modules = new JsonObject();
		for (Module m : ALL) {
			JsonObject o = new JsonObject();
			o.addProperty("enabled", m.enabled);
			if (m instanceof HudModule h) {
				o.addProperty("x", h.x);
				o.addProperty("y", h.y);
			}
			JsonObject settings = new JsonObject();
			for (Setting s : m.settings) settings.add(s.id, s.save());
			if (!m.settings.isEmpty()) o.add("settings", settings);
			modules.add(m.id, o);
		}
		JsonObject root = new JsonObject();
		root.add("modules", modules);
		return root;
	}

	public static void save() {
		JsonObject root = snapshot();
		try {
			Path tmp = FILE.resolveSibling("kecksclient.json.tmp");
			Files.createDirectories(FILE.getParent());
			Files.writeString(tmp, GSON.toJson(root), StandardCharsets.UTF_8);
			Files.move(tmp, FILE, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
		} catch (Exception e) {
			org.slf4j.LoggerFactory.getLogger("kecksclient").warn("Config not saved", e);
		}
	}
}
