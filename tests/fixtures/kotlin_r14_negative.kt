package sample

import kotlin.coroutines.cancellation.CancellationException

suspend fun suspendCall(): String = "ok"

suspend fun loadUser(): Result<String> {
    return runCatching { suspendCall() }.onFailure {
        if (it is CancellationException) throw it
    }
}
