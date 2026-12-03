package sample

import kotlin.coroutines.cancellation.CancellationException

suspend fun syncData() {
    try {
        fetchRemote()
    } catch (e: CancellationException) {
        println("cancelled")
    }
}

suspend fun fetchRemote() {}
