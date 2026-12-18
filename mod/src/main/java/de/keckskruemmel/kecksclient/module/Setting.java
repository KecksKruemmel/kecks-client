package de.keckskruemmel.kecksclient.module;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

public abstract class Setting {
	public final String id;
	public final String name;

	protected Setting(String id, String name) {
		this.id = id;
		this.name = name;
	}

	public abstract JsonElement save();

	public abstract void load(JsonElement json);

	public static final class Bool extends Setting {
		public boolean value;

		public Bool(String id, String name, boolean value) {
			super(id, name);
			this.value = value;
		}

		public JsonElement save() {
			return new JsonPrimitive(value);
		}

		public void load(JsonElement json) {
			if (json.isJsonPrimitive() && json.getAsJsonPrimitive().isBoolean()) value = json.getAsBoolean();
		}
	}

	public static final class Number extends Setting {
		public final double min, max, step;
		public final String unit;
		public double value;

		public Number(String id, String name, double value, double min, double max, double step, String unit) {
			super(id, name);
			this.value = value;
			this.min = min;
			this.max = max;
			this.step = step;
			this.unit = unit;
		}

		public void set(double v) {
			v = Math.round(v / step) * step;
			value = Math.max(min, Math.min(max, v));
		}

		public double fraction() {
			return (value - min) / (max - min);
		}

		public String text() {
			String n = step >= 1 ? String.valueOf((long) value) : String.format(java.util.Locale.ROOT, "%.2f", value).replaceAll("0+$", "").replaceAll("\\.$", "");
			return n.replace('.', ',') + de.keckskruemmel.kecksclient.gui.Lang.tr(unit);
		}

		public JsonElement save() {
			return new JsonPrimitive(value);
		}

		public void load(JsonElement json) {
			if (json.isJsonPrimitive() && json.getAsJsonPrimitive().isNumber()) set(json.getAsDouble());
		}
	}

	public static final class Choice extends Setting {
		public final String[] options;
		public int index;

		public Choice(String id, String name, int index, String... options) {
			super(id, name);
			this.options = options;
			this.index = index;
		}

		public String text() {
			return options[index];
		}

		public void cycle(int by) {
			index = Math.floorMod(index + by, options.length);
		}

		public JsonElement save() {
			return new JsonPrimitive(options[index]);
		}

		public void load(JsonElement json) {
			if (!json.isJsonPrimitive()) return;
			for (int i = 0; i < options.length; i++) if (options[i].equals(json.getAsString())) index = i;
		}
	}
}
