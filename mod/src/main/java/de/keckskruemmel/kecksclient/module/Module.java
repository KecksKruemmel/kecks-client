package de.keckskruemmel.kecksclient.module;

import net.minecraft.client.Minecraft;

import java.util.ArrayList;
import java.util.List;

public class Module {
	public enum Category {
		HUD("HUD"), PVP("PvP"), GAME("Spiel"), VISUAL("Optik"), PERF("Leistung"), CLIENT("Client");

		public final String title;

		Category(String title) {
			this.title = title;
		}
	}

	public final String id;
	public final String name;
	public final String description;
	public final Category category;
	public final boolean toggleable;
	public final List<Setting> settings = new ArrayList<>();
	public boolean enabled;

	public Module(String id, String name, String description, Category category, boolean enabled) {
		this(id, name, description, category, enabled, true);
	}

	public Module(String id, String name, String description, Category category, boolean enabled, boolean toggleable) {
		this.id = id;
		this.name = name;
		this.description = description;
		this.category = category;
		this.enabled = enabled || !toggleable;
		this.toggleable = toggleable;
	}

	protected <S extends Setting> S add(S setting) {
		settings.add(setting);
		return setting;
	}

	public void setEnabled(boolean on) {
		if (!toggleable || on == enabled) return;
		enabled = on;
		onToggle();
	}

	protected void onToggle() {
	}

	public void tick(Minecraft mc) {
	}
}
