package de.keckskruemmel.kecksclient.hud;

import de.keckskruemmel.kecksclient.gui.Draw;
import de.keckskruemmel.kecksclient.gui.Lang;
import de.keckskruemmel.kecksclient.module.Modules;
import de.keckskruemmel.kecksclient.module.Setting;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.Vec3;

import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

public final class HudElements {
	private HudElements() {
	}

	public static final class Clicks {
		private static final ArrayDeque<Long> LEFT = new ArrayDeque<>();
		private static final ArrayDeque<Long> RIGHT = new ArrayDeque<>();

		public static void click(int button) {
			ArrayDeque<Long> list = button == 0 ? LEFT : button == 1 ? RIGHT : null;
			if (list != null) list.add(System.currentTimeMillis());
		}

		public static int left() {
			return count(LEFT);
		}

		public static int right() {
			return count(RIGHT);
		}

		private static int count(ArrayDeque<Long> list) {
			long cut = System.currentTimeMillis() - 1000;
			while (!list.isEmpty() && list.peekFirst() < cut) list.pollFirst();
			return list.size();
		}
	}

	public static final class Fps extends HudModule {
		public Fps() {
			super("fps", "FPS", "Bilder pro Sekunde", true, 0.005, 0.01);
		}

		protected List<String> lines(Minecraft mc) {
			return List.of(mc.getFps() + " FPS");
		}
	}

	public static final class Cps extends HudModule {
		private final Setting.Bool right = add(new Setting.Bool("right", "Rechtsklicks zeigen", true));

		public Cps() {
			super("cps", "CPS", "Klicks pro Sekunde", false, 0.005, 0.05);
		}

		protected List<String> lines(Minecraft mc) {
			return List.of(right.value ? Clicks.left() + " | " + Clicks.right() + " CPS" : Clicks.left() + " CPS");
		}
	}

	public static final class Coords extends HudModule {
		private final Setting.Bool nether = add(new Setting.Bool("nether", "Nether-Umrechnung", false));
		private final Setting.Bool decimals = add(new Setting.Bool("decimals", "Nachkommastellen", false));

		public Coords() {
			super("coords", "Koordinaten", "Deine Position in der Welt", true, 0.005, 0.09);
		}

		private String format(double v) {
			return decimals.value ? String.format(Locale.ROOT, "%.1f", v) : String.valueOf((int) Math.floor(v));
		}

		protected List<String> lines(Minecraft mc) {
			Player p = mc.player;
			if (p == null) return List.of();
			List<String> out = new ArrayList<>();
			out.add("X " + format(p.getX()) + "  Y " + format(p.getY()) + "  Z " + format(p.getZ()));
			if (nether.value) {
				boolean inNether = p.level().dimension() == net.minecraft.world.level.Level.NETHER;
				double f = inNether ? 8 : 0.125;
				out.add((inNether ? Lang.tr("Oberwelt ") : Lang.tr("Nether ")) + "X " + format(p.getX() * f) + "  Z " + format(p.getZ() * f));
			}
			return out;
		}
	}

	public static final class Direction extends HudModule {
		private static final String[] NAMES = {"Süd (+Z)", "Südwest", "West (-X)", "Nordwest", "Nord (-Z)", "Nordost", "Ost (+X)", "Südost"};

		public Direction() {
			super("direction", "Richtung", "Himmelsrichtung, in die du schaust", false, 0.005, 0.15);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			int i = Math.floorMod(Math.round(mc.player.getYRot() / 45f), 8);
			return List.of(NAMES[i]);
		}
	}

	public static final class Ping extends HudModule {
		public Ping() {
			super("ping", "Ping", "Verzögerung zum Server", false, 0.005, 0.19);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null || mc.getConnection() == null) return List.of();
			PlayerInfo info = mc.getConnection().getPlayerInfo(mc.player.getUUID());
			return List.of((info == null ? 0 : info.getLatency()) + " ms");
		}
	}

	public static final class Clock extends HudModule {
		private final Setting.Bool seconds = add(new Setting.Bool("seconds", "Sekunden", false));

		public Clock() {
			super("clock", "Uhrzeit", "Echte Uhrzeit", false, 0.005, 0.23);
		}

		protected List<String> lines(Minecraft mc) {
			return List.of(LocalTime.now().format(DateTimeFormatter.ofPattern(seconds.value ? "HH:mm:ss" : "HH:mm")));
		}
	}

	public static final class Speed extends HudModule {
		private Vec3 last;
		private double speed;

		public Speed() {
			super("speed", "Tempo", "Blöcke pro Sekunde", false, 0.005, 0.27);
		}

		public void tick(Minecraft mc) {
			if (mc.player == null) return;
			Vec3 now = mc.player.position();
			if (last != null) speed = speed * 0.6 + Math.hypot(now.x - last.x, now.z - last.z) * 20 * 0.4;
			last = now;
		}

		protected List<String> lines(Minecraft mc) {
			return List.of(String.format(Locale.ROOT, "%.1f m/s", speed).replace('.', ','));
		}
	}

	public static final class Server extends HudModule {
		public Server() {
			super("server", "Server", "Adresse des Servers", false, 0.005, 0.31);
		}

		protected List<String> lines(Minecraft mc) {
			ServerData data = mc.getCurrentServer();
			return List.of(data == null ? "Einzelspieler" : data.ip);
		}
	}

	public static final class Day extends HudModule {
		public Day() {
			super("day", "Spieltag", "Wie viele Tage die Welt alt ist", false, 0.005, 0.35);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.level == null) return List.of();
			return List.of(Lang.tr("Tag ") + (mc.level.getDayTime() / 24000L + 1));
		}
	}

	public static final class Biome extends HudModule {
		public Biome() {
			super("biome", "Biom", "Biom an deiner Position", false, 0.005, 0.39);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.level == null || mc.player == null) return List.of();
			BlockPos pos = mc.player.blockPosition();
			return mc.level.getBiome(pos).unwrapKey().map(k -> {
				String path = k.identifier().getPath().replace('_', ' ');
				return List.of(Character.toUpperCase(path.charAt(0)) + path.substring(1));
			}).orElse(List.of());
		}
	}

	public static final class Keystrokes extends HudModule {
		private final Setting.Bool mouse = add(new Setting.Bool("mouse", "Maustasten", true));
		private final Setting.Bool space = add(new Setting.Bool("space", "Leertaste", true));

		public Keystrokes() {
			super("keystrokes", "Tasten", "Zeigt WASD, Maus und Leertaste", true, 0.92, 0.02);
		}

		protected int contentWidth(Minecraft mc) {
			return 58;
		}

		protected int contentHeight(Minecraft mc) {
			return 38 + (mouse.value ? 20 : 0) + (space.value ? 10 : 0);
		}

		private void key(GuiGraphics g, int x, int y, int w, int h, String label, KeyMapping key) {
			HudStyle style = Modules.STYLE;
			boolean down = key.isDown();
			Draw.box(g, x, y, w, h, down ? Draw.accent() : (Math.max(0xB3, style.backgroundColor() >>> 24) << 24) | (style.backgroundColor() & 0xFFFFFF));
			int color = down ? Draw.ON_ACCENT() : style.color();
			int tw = Draw.width(label, style.pixel.value);
			Draw.string(g, label, x + (w - tw) / 2, y + (h - 8) / 2 + 1, color, style.pixel.value, style.shadow.value && !down);
		}

		protected boolean framed() {
			return false;
		}

		protected void drawContent(GuiGraphics g, Minecraft mc, int x, int y) {
			var o = mc.options;
			key(g, x + 20, y, 18, 18, "W", o.keyUp);
			key(g, x, y + 20, 18, 18, "A", o.keyLeft);
			key(g, x + 20, y + 20, 18, 18, "S", o.keyDown);
			key(g, x + 40, y + 20, 18, 18, "D", o.keyRight);
			int row = y + 40;
			if (mouse.value) {
				key(g, x, row, 28, 18, "LMB", o.keyAttack);
				key(g, x + 30, row, 28, 18, "RMB", o.keyUse);
				row += 20;
			}
			if (space.value) key(g, x, row, 58, 8, "", o.keyJump);
		}
	}

	public static final class Armor extends HudModule {
		private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET, EquipmentSlot.MAINHAND};
		private final Setting.Bool percent = add(new Setting.Bool("percent", "Haltbarkeit in Prozent", false));

		public Armor() {
			super("armor", "Rüstung", "Rüstung und Haltbarkeit", false, 0.9, 0.6);
		}

		private List<ItemStack> items(Minecraft mc) {
			List<ItemStack> out = new ArrayList<>();
			if (mc.player == null) return out;
			for (EquipmentSlot slot : SLOTS) {
				ItemStack stack = mc.player.getItemBySlot(slot);
				if (!stack.isEmpty()) out.add(stack);
			}
			return out;
		}

		private String durability(ItemStack stack) {
			if (!stack.isDamageableItem()) return stack.getCount() > 1 ? String.valueOf(stack.getCount()) : "";
			int left = stack.getMaxDamage() - stack.getDamageValue();
			return percent.value ? left * 100 / stack.getMaxDamage() + " %" : String.valueOf(left);
		}

		protected int contentWidth(Minecraft mc) {
			boolean pixel = Modules.STYLE.pixel.value;
			return 18 + items(mc).stream().mapToInt(s -> Draw.width(durability(s), pixel)).max().orElse(0);
		}

		protected int contentHeight(Minecraft mc) {
			return items(mc).size() * 17 - 1;
		}

		protected void drawContent(GuiGraphics g, Minecraft mc, int x, int y) {
			HudStyle style = Modules.STYLE;
			int row = y;
			for (ItemStack stack : items(mc)) {
				g.renderItem(stack, x, row);
				Draw.string(g, durability(stack), x + 18, row + 4, style.color(), style.pixel.value, style.shadow.value);
				row += 17;
			}
		}
	}
}
