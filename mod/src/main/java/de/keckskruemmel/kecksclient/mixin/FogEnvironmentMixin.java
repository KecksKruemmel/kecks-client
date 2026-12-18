package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.fog.FogData;
import net.minecraft.client.renderer.fog.environment.LavaFogEnvironment;
import net.minecraft.client.renderer.fog.environment.WaterFogEnvironment;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin({LavaFogEnvironment.class, WaterFogEnvironment.class})
public abstract class FogEnvironmentMixin {
	@Inject(method = "setupFog", at = @At("TAIL"))
	private void kecksclient$clear(FogData fog, Camera camera, ClientLevel level, float distance, DeltaTracker delta, CallbackInfo ci) {
		if (!Modules.CLEAR_VIEW.enabled) return;
		float end = (float) ((Object) this instanceof LavaFogEnvironment ? Modules.CLEAR_VIEW.lava.value : Modules.CLEAR_VIEW.water.value);
		if (fog.environmentalEnd < end) {
			fog.environmentalStart = Math.min(fog.environmentalStart, 0);
			fog.environmentalEnd = end;
		}
	}
}
