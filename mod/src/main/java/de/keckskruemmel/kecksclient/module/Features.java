package de.keckskruemmel.kecksclient.module;

import de.keckskruemmel.kecksclient.KecksClient;
import net.minecraft.client.Minecraft;

public final class Features {
	private Features() {
	}

	public static final class AutoSprint extends Module {
		public AutoSprint() {
			super("auto_sprint", "Auto-Sprint", "Sprintet von selbst, sobald du nach vorne läufst", Category.GAME, false);
		}

		public void tick(Minecraft mc) {
			if (enabled && mc.player != null && mc.options.keyUp.isDown() && !mc.player.isShiftKeyDown()) mc.options.keySprint.setDown(true);
		}

		protected void onToggle() {
			Minecraft mc = Minecraft.getInstance();
			if (!enabled) mc.options.keySprint.setDown(false);
		}
	}

	public static final class ToggleSneak extends Module {
		public ToggleSneak() {
			super("toggle_sneak", "Schleichen umschalten", "Schleichtaste einmal drücken statt halten", Category.GAME, false);
		}

		public void tick(Minecraft mc) {
			if (!mc.options.toggleCrouch().get()) mc.options.toggleCrouch().set(true);
		}

		protected void onToggle() {
			if (!enabled) Minecraft.getInstance().options.toggleCrouch().set(false);
		}
	}

	public static final class Zoom extends Module {
		public final Setting.Number strength = add(new Setting.Number("strength", "Stärke", 4, 2, 10, 0.5, "x"));
		public final Setting.Bool smooth = add(new Setting.Bool("smooth", "Weich zoomen", true));
		public final Setting.Bool scroll = add(new Setting.Bool("scroll", "Mit Mausrad anpassen", true));
		private double current = 1, extra = 1;

		public Zoom() {
			super("zoom", "Zoom", "Taste C halten zum Heranzoomen", Category.GAME, true);
		}

		public boolean active() {
			return enabled && KecksClient.ZOOM.isDown() && Minecraft.getInstance().screen == null;
		}

		public boolean scrolled(double amount) {
			if (!active() || !scroll.value) return false;
			extra = Math.max(0.25, Math.min(4, extra * (amount > 0 ? 1.15 : 1 / 1.15)));
			return true;
		}

		public float apply(float fov, float partial) {
			double target = active() ? strength.value * extra : 1;
			if (!active()) extra = 1;
			current = smooth.value ? current + (target - current) * 0.25 : target;
			if (Math.abs(current - target) < 0.01) current = target;
			return (float) (fov / current);
		}
	}

	public static final class Fullbright extends Module {
		public Fullbright() {
			super("fullbright", "Fullbright", "Alles hell, auch in Höhlen und nachts", Category.VISUAL, false);
		}
	}

	public static final class NoHurtCam extends Module {
		public NoHurtCam() {
			super("no_hurt_cam", "Kein Schadenswackeln", "Kamera wackelt nicht, wenn du getroffen wirst", Category.VISUAL, false);
		}
	}

	public static final class LowFire extends Module {
		public final Setting.Number height = add(new Setting.Number("height", "Absenken", 30, 10, 60, 5, " %"));

		public LowFire() {
			super("low_fire", "Kleines Feuer", "Feuer verdeckt weniger vom Bildschirm", Category.VISUAL, true);
		}
	}

	public static final class NoRain extends Module {
		public final Setting.Choice mode = add(new Setting.Choice("mode", "Wetter", 0, "Klar", "Regen", "Gewitter"));

		public NoRain() {
			super("no_rain", "Wetter-Changer", "Eigenes Wetter nur bei dir, der Server bleibt unverändert", Category.VISUAL, false);
		}

		public float rain() {
			return mode.index == 0 ? 0f : 1f;
		}

		public float thunder() {
			return mode.index == 2 ? 1f : 0f;
		}
	}

	public static final class Nametag extends Module {
		private static final int[] COLORS = {0xFFFFFF, 0, 0xFFC94A, 0x55E6E6, 0x7EE07E, 0xF59AC8, 0xB79CF0};
		public final Setting.Choice color = add(new Setting.Choice("color", "Farbe", 1, "Weiß", "Akzent", "Gold", "Aqua", "Grün", "Rosa", "Lila"));
		public final Setting.Bool bold = add(new Setting.Bool("bold", "Fett", false));
		public final Setting.Bool hearts = add(new Setting.Bool("hearts", "Leben dahinter", false));

		public Nametag() {
			super("own_nametag", "Eigener Nametag", "Dein Name über dir, wenn du mit F5 umschaltest", Category.VISUAL, true);
		}

		public int rgb() {
			return color.index == 1 ? Modules.MENU.accent() & 0xFFFFFF : COLORS[color.index];
		}
	}

	public static final class Menu extends Module {
		private static final int[] ACCENTS = {0, 0xFFE8A95B, 0xFFC9895B, 0xFFE8727F, 0xFF7FCFA0, 0xFF7FB2EE, 0xFFB79CF0};
		public final Setting.Choice theme = add(new Setting.Choice("theme", "Farbschema", 0, "Keks", "Zartbitter", "Milchkeks", "Minzschoko", "Himbeere", "Mitternacht"));
		public final Setting.Choice accent = add(new Setting.Choice("accent", "Akzentfarbe", 0, "Passend", "Teig", "Karamell", "Erdbeere", "Minze", "Blaubeere", "Lavendel"));
		public final Setting.Number opacity = add(new Setting.Number("opacity", "Deckkraft", 98, 60, 100, 2, " %"));
		public final Setting.Bool dim = add(new Setting.Bool("dim", "Hintergrund abdunkeln", true));
		public final Setting.Bool pixelTitles = add(new Setting.Bool("pixel_titles", "Überschriften in Kecks-Pixel", true));
		public final Setting.Bool pixelAll = add(new Setting.Bool("pixel_all", "Alles in Kecks-Pixel", false));
		public final Setting.Choice language = add(new Setting.Choice("language", "Sprache", 0, "Automatisch", "Deutsch", "English", "Français", "Español", "Polski", "Türkçe"));
		public final Setting.Bool animate = add(new Setting.Bool("animate", "Weich einblenden", true));

		public Menu() {
			super("menu", "Menü", "Öffnen mit Rechts-Shift, änderbar unter Steuerung", Category.CLIENT, true, false);
		}

		public int accent() {
			return accent.index == 0 ? de.keckskruemmel.kecksclient.gui.Draw.themeAccent() : ACCENTS[accent.index];
		}
	}
}
