package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.network.chat.numbers.BlankFormat;
import net.minecraft.network.chat.numbers.NumberFormat;
import net.minecraft.network.chat.numbers.StyledFormat;
import net.minecraft.world.scores.Objective;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Objective.class)
public abstract class ObjectiveMixin {
	@Inject(method = "numberFormatOrDefault", at = @At("HEAD"), cancellable = true)
	private void kecksclient$noNumbers(NumberFormat fallback, CallbackInfoReturnable<NumberFormat> cir) {
		if (fallback == StyledFormat.SIDEBAR_DEFAULT && Modules.SCOREBOARD.enabled && Modules.SCOREBOARD.numbers.value) cir.setReturnValue(BlankFormat.INSTANCE);
	}
}
