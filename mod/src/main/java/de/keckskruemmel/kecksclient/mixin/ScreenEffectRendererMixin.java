package de.keckskruemmel.kecksclient.mixin;

import com.mojang.blaze3d.vertex.PoseStack;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.ScreenEffectRenderer;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(ScreenEffectRenderer.class)
public abstract class ScreenEffectRendererMixin {
	@Inject(method = "renderFire", at = @At("HEAD"))
	private static void kecksclient$lowFire(PoseStack pose, MultiBufferSource buffers, TextureAtlasSprite sprite, CallbackInfo ci) {
		if (Modules.LOW_FIRE.enabled) pose.translate(0, -Modules.LOW_FIRE.height.value / 100.0, 0);
	}

	@Inject(method = "renderWater", at = @At("HEAD"), cancellable = true)
	private static void kecksclient$noWater(Minecraft mc, PoseStack pose, MultiBufferSource buffers, CallbackInfo ci) {
		if (Modules.NO_WATER.enabled) ci.cancel();
	}
}
