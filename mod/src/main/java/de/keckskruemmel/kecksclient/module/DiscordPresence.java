package de.keckskruemmel.kecksclient.module;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;

import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.net.StandardProtocolFamily;
import java.net.UnixDomainSocketAddress;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.channels.Channels;
import java.nio.channels.SocketChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

public final class DiscordPresence extends Module {
	private static final Path ID_FILE = FabricLoader.getInstance().getConfigDir().resolve("kecksclient-discord.txt");
	public final Setting.Bool server = add(new Setting.Bool("server", "Servername zeigen", false));
	public final Setting.Bool time = add(new Setting.Bool("time", "Spielzeit zeigen", true));

	private volatile Thread worker;
	private volatile String details = "Spielt Minecraft";
	private long start;

	public DiscordPresence() {
		super("discord_presence", "Discord-Status", "Zeigt in Discord, dass du den Kecks Client spielst. Braucht die Anwendungs-ID in config/kecksclient-discord.txt", Category.GAME, false);
	}

	protected void onToggle() {
		if (!enabled) worker = null;
	}

	public void tick(Minecraft mc) {
		if (worker == null) {
			start = System.currentTimeMillis() / 1000;
			Thread t = new Thread(this::run, "kecksclient-discord");
			t.setDaemon(true);
			worker = t;
			t.start();
		}
		if (mc.level == null) details = "Im Menü";
		else if (mc.hasSingleplayerServer()) details = "Einzelspieler";
		else if (server.value && mc.getCurrentServer() != null) details = "Auf " + mc.getCurrentServer().ip;
		else details = "Mehrspieler";
	}

	private static String clientId() {
		try {
			String id = Files.readString(ID_FILE, StandardCharsets.UTF_8).strip();
			return id.matches("\\d{15,25}") ? id : null;
		} catch (Exception e) {
			return null;
		}
	}

	private interface Pipe extends AutoCloseable {
		InputStream in();

		OutputStream out();
	}

	private static Pipe open() {
		for (int i = 0; i < 10; i++) {
			try {
				if (System.getProperty("os.name").toLowerCase().contains("win")) {
					RandomAccessFile f = new RandomAccessFile("\\\\.\\pipe\\discord-ipc-" + i, "rw");
					InputStream fin = new java.io.FileInputStream(f.getFD());
					OutputStream fout = new java.io.FileOutputStream(f.getFD());
					return new Pipe() {
						public InputStream in() {
							return fin;
						}

						public OutputStream out() {
							return fout;
						}

						public void close() throws java.io.IOException {
							f.close();
						}
					};
				}
				String dir = System.getenv("XDG_RUNTIME_DIR");
				if (dir == null) dir = System.getenv("TMPDIR");
				if (dir == null) dir = "/tmp";
				SocketChannel ch = SocketChannel.open(StandardProtocolFamily.UNIX);
				ch.connect(UnixDomainSocketAddress.of(Path.of(dir, "discord-ipc-" + i)));
				return new Pipe() {
					public InputStream in() {
						return Channels.newInputStream(ch);
					}

					public OutputStream out() {
						return Channels.newOutputStream(ch);
					}

					public void close() throws java.io.IOException {
						ch.close();
					}
				};
			} catch (Exception ignored) {
			}
		}
		return null;
	}

	private static void send(OutputStream out, int op, String json) throws java.io.IOException {
		byte[] body = json.getBytes(StandardCharsets.UTF_8);
		ByteBuffer b = ByteBuffer.allocate(8 + body.length).order(ByteOrder.LITTLE_ENDIAN);
		b.putInt(op).putInt(body.length).put(body);
		out.write(b.array());
		out.flush();
	}

	private static void skipReply(InputStream in) throws java.io.IOException {
		byte[] head = in.readNBytes(8);
		if (head.length < 8) throw new java.io.IOException("closed");
		int len = ByteBuffer.wrap(head, 4, 4).order(ByteOrder.LITTLE_ENDIAN).getInt();
		if (len < 0 || len > 65536) throw new java.io.IOException("bad frame");
		in.readNBytes(len);
	}

	private void run() {
		Thread me = Thread.currentThread();
		String id = clientId();
		if (id == null) return;
		while (worker == me) {
			try (Pipe pipe = open()) {
				if (pipe == null) {
					Thread.sleep(15000);
					continue;
				}
				JsonObject hello = new JsonObject();
				hello.addProperty("v", 1);
				hello.addProperty("client_id", id);
				send(pipe.out(), 0, hello.toString());
				skipReply(pipe.in());
				while (worker == me) {
					JsonObject activity = new JsonObject();
					activity.addProperty("details", details);
					activity.addProperty("state", "Kecks Client");
					if (time.value) {
						JsonObject ts = new JsonObject();
						ts.addProperty("start", start);
						activity.add("timestamps", ts);
					}
					JsonObject args = new JsonObject();
					args.addProperty("pid", ProcessHandle.current().pid());
					args.add("activity", activity);
					JsonObject cmd = new JsonObject();
					cmd.addProperty("cmd", "SET_ACTIVITY");
					cmd.add("args", args);
					cmd.addProperty("nonce", java.util.UUID.randomUUID().toString());
					send(pipe.out(), 1, cmd.toString());
					skipReply(pipe.in());
					Thread.sleep(15000);
				}
			} catch (InterruptedException e) {
				return;
			} catch (Exception e) {
				try {
					Thread.sleep(15000);
				} catch (InterruptedException ie) {
					return;
				}
			}
		}
	}
}
