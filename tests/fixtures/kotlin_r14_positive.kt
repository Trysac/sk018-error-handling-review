package sample

suspend fun suspendCall(): String = "ok"

suspend fun loadUser(): Result<String> {
    return runCatching { suspendCall() }
}
