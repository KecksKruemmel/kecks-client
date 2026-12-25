package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Camera;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.Level;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Camera.class)
public abstract class CameraMixin {
	@Shadow
	protected abstract void setRotation(float yRot, float xRot);

	//#if modern
	@Inject(method = "update", at = @At("TAIL"))
	private void kecksclient$freelook(net.minecraft.client.DeltaTracker delta, CallbackInfo ci) {
		if (Modules.FREELOOK.active()) setRotation(Modules.FREELOOK.yaw(), Modules.FREELOOK.pitch());
	}

	@Inject(method = "calculateFov", at = @At("RETURN"), cancellable = true)
	private void kecksclient$zoom(float partial, org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable<Float> cir) {
		cir.setReturnValue(Modules.ZOOM.apply(cir.getReturnValue(), partial));
	}
	//#else
	@Inject(method = "setup", at = @At("TAIL"))
	private void kecksclient$freelook(Level level, Entity entity, boolean detached, boolean mirror, float partial, CallbackInfo ci) {
		if (Modules.FREELOOK.active()) setRotation(Modules.FREELOOK.yaw(), Modules.FREELOOK.pitch());
	}
	//#endif
}
