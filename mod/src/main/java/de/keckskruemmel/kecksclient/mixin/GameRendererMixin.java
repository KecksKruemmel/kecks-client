package de.keckskruemmel.kecksclient.mixin;

import com.mojang.blaze3d.vertex.PoseStack;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Camera;
import net.minecraft.client.renderer.GameRenderer;
import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(GameRenderer.class)
public abstract class GameRendererMixin {
	@Inject(method = "getFov", at = @At("RETURN"), cancellable = true)
	private void kecksclient$zoom(Camera camera, float partial, boolean useOption, CallbackInfoReturnable<Float> cir) {
		if (useOption) cir.setReturnValue(Modules.ZOOM.apply(cir.getReturnValue(), partial));
	}

	@Inject(method = "displayItemActivation", at = @At("HEAD"), cancellable = true)
	private void kecksclient$noTotem(ItemStack stack, CallbackInfo ci) {
		if (Modules.NO_TOTEM_ANIM.hides(stack)) ci.cancel();
	}

	@Inject(method = "bobHurt", at = @At("HEAD"), cancellable = true)
	private void kecksclient$noHurtCam(PoseStack pose, float partial, CallbackInfo ci) {
		if (Modules.NO_HURT_CAM.enabled) ci.cancel();
	}
}
