package de.keckskruemmel.kecksclient.mixin;

//#if modern
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.ClientClockManager;
import net.minecraft.core.Holder;
import net.minecraft.world.clock.WorldClock;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(ClientClockManager.class)
public abstract class ClientClockManagerMixin {
	@Inject(method = "getTotalTicks", at = @At("HEAD"), cancellable = true)
	private void kecksclient$dayTime(Holder<WorldClock> clock, CallbackInfoReturnable<Long> cir) {
		if (Modules.DAY_TIME.enabled) cir.setReturnValue(Modules.DAY_TIME.value());
	}
}
//#else
@org.spongepowered.asm.mixin.Mixin(net.minecraft.client.multiplayer.ClientLevel.class)
public abstract class ClientClockManagerMixin {
}
//#endif
