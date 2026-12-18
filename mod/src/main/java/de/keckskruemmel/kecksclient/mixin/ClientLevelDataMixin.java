package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.multiplayer.ClientLevel;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(ClientLevel.ClientLevelData.class)
public abstract class ClientLevelDataMixin {
	@Inject(method = "getDayTime", at = @At("HEAD"), cancellable = true)
	private void kecksclient$dayTime(CallbackInfoReturnable<Long> cir) {
		if (Modules.DAY_TIME.enabled) cir.setReturnValue(Modules.DAY_TIME.value());
	}
}
