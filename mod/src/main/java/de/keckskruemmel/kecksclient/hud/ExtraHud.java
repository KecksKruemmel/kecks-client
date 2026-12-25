package de.keckskruemmel.kecksclient.hud;

import de.keckskruemmel.kecksclient.gui.Lang;
import net.minecraft.client.Minecraft;
import net.minecraft.core.BlockPos;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.LightLayer;

import java.util.List;
import java.util.Locale;

public final class ExtraHud {
	private static final long START = System.currentTimeMillis();

	private ExtraHud() {
	}

	public static final class Memory extends HudModule {
		public Memory() {
			super("memory", "Arbeitsspeicher", "Wie viel RAM Minecraft gerade benutzt", false, 0.005, 0.43);
		}

		protected List<String> lines(Minecraft mc) {
			Runtime rt = Runtime.getRuntime();
			double used = (rt.totalMemory() - rt.freeMemory()) / 1073741824.0;
			double max = rt.maxMemory() / 1073741824.0;
			return List.of(String.format(Locale.ROOT, "RAM %.1f / %.1f GB", used, max));
		}
	}

	public static final class Session extends HudModule {
		public Session() {
			super("session", "Sitzungszeit", "Wie lange Minecraft schon offen ist", false, 0.005, 0.47);
		}

		protected List<String> lines(Minecraft mc) {
			long s = (System.currentTimeMillis() - START) / 1000;
			return List.of(String.format(Locale.ROOT, "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60));
		}
	}

	public static final class Health extends HudModule {
		public Health() {
			super("health", "Lebenspunkte", "Deine Leben als Zahl", false, 0.005, 0.51);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			String hp = String.format(Locale.ROOT, "%.1f", mc.player.getHealth()).replace(".0", "");
			float extra = mc.player.getAbsorptionAmount();
			if (extra > 0) hp += " +" + String.format(Locale.ROOT, "%.1f", extra).replace(".0", "");
			return List.of(hp + " HP");
		}
	}

	public static final class ItemCount extends HudModule {
		public ItemCount() {
			super("item_count", "Item-Zähler", "Wie viele Stück vom Item in deiner Hand du insgesamt hast", false, 0.005, 0.55);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			ItemStack held = mc.player.getMainHandItem();
			if (held.isEmpty()) return List.of();
			int total = 0;
			var inv = mc.player.getInventory();
			for (int i = 0; i < inv.getContainerSize(); i++) {
				ItemStack s = inv.getItem(i);
				if (ItemStack.isSameItemSameComponents(s, held)) total += s.getCount();
			}
			return List.of(held.getHoverName().getString() + " x" + total);
		}
	}

	public static final class Inventory extends HudModule {
		public Inventory() {
			super("inventory_hud", "Inventar", "Zeigt die 27 Slots deines Inventars", false, 0.005, 0.66);
		}

		protected int contentWidth(Minecraft mc) {
			return 9 * 18 - 2;
		}

		protected int contentHeight(Minecraft mc) {
			return 3 * 18 - 2;
		}

		protected void drawContent(net.minecraft.client.gui.GuiGraphics g, Minecraft mc, int x, int y) {
			if (mc.player == null) return;
			var inv = mc.player.getInventory();
			for (int i = 0; i < 27; i++) {
				ItemStack s = inv.getItem(9 + i);
				int sx = x + i % 9 * 18, sy = y + i / 9 * 18;
				g.fill(sx, sy, sx + 16, sy + 16, 0x30FFFFFF);
				if (s.isEmpty()) continue;
				g.renderItem(s, sx, sy);
				g.renderItemDecorations(mc.font, s, sx, sy);
			}
		}
	}

	public static final class Light extends HudModule {
		public Light() {
			super("light", "Lichtlevel", "Licht an deiner Position, unter 8 spawnen Monster", false, 0.005, 0.59);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.level == null || mc.player == null) return List.of();
			BlockPos pos = mc.player.blockPosition();
			int block = mc.level.getBrightness(LightLayer.BLOCK, pos);
			int sky = mc.level.getBrightness(LightLayer.SKY, pos);
			return List.of(Lang.tr("Licht ") + block + " | " + Lang.tr("Himmel ") + sky);
		}
	}
}
