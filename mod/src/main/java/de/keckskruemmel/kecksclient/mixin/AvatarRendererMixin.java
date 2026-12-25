package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.ChatFormatting;
import de.keckskruemmel.kecksclient.render.WingsLayer;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.entity.EntityRendererProvider;
import net.minecraft.client.renderer.entity.player.AvatarRenderer;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.world.entity.Avatar;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(AvatarRenderer.class)
public abstract class AvatarRendererMixin {
	@Inject(method = "<init>", at = @At("TAIL"))
	@SuppressWarnings({"unchecked", "rawtypes"})
	private void kecksclient$wings(EntityRendererProvider.Context context, boolean slim, CallbackInfo ci) {
		((LivingEntityRendererInvoker) this).kecksclient$addLayer(new WingsLayer((AvatarRenderer) (Object) this));
	}

	private static boolean kecksclient$own(Avatar entity) {
		Minecraft mc = Minecraft.getInstance();
		return Modules.NAMETAG.enabled && entity == mc.player && !mc.options.hideGui && !mc.options.getCameraType().isFirstPerson();
	}

	@Inject(method = "shouldShowName(Lnet/minecraft/world/entity/Avatar;D)Z", at = @At("HEAD"), cancellable = true)
	private void kecksclient$showOwn(Avatar entity, double distance, CallbackInfoReturnable<Boolean> cir) {
		if (kecksclient$own(entity)) cir.setReturnValue(true);
	}

	@Inject(method = "extractRenderState(Lnet/minecraft/world/entity/Avatar;Lnet/minecraft/client/renderer/entity/state/AvatarRenderState;F)V", at = @At("TAIL"))
	private void kecksclient$cosmetics(Avatar entity, AvatarRenderState state, float partial, CallbackInfo ci) {
		if (Modules.COSMETICS.enabled && state.skin != null) state.skin = Modules.COSMETICS.apply(entity.getUUID(), state.skin);
	}

	@Inject(method = "extractRenderState(Lnet/minecraft/world/entity/Avatar;Lnet/minecraft/client/renderer/entity/state/AvatarRenderState;F)V", at = @At("TAIL"))
	private void kecksclient$styleOwn(Avatar entity, AvatarRenderState state, float partial, CallbackInfo ci) {
		if (state.nameTag == null) return;
		if (!kecksclient$own(entity)) {
			if (Modules.NICK_HIDER.enabled && entity == Minecraft.getInstance().player) state.nameTag = Modules.NICK_HIDER.hide(state.nameTag);
			return;
		}
		MutableComponent name = state.nameTag.copy().withStyle(s -> s.withColor(Modules.NAMETAG.rgb()).withBold(Modules.NAMETAG.bold.value));
		if (Modules.NAMETAG.hearts.value) {
			name.append(Component.literal(" " + Math.round(entity.getHealth()) + " \u2764").withStyle(ChatFormatting.RED).withStyle(s -> s.withBold(false)));
		}
		state.nameTag = Modules.NICK_HIDER.hide(name);
	}
}
