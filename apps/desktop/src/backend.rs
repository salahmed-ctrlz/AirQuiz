//! What the shell needs from a server, so it can be tried against a stand-in.

use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;

use airquiz_server::RunningServer;

pub type Task<'a> = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

pub trait Backend: Send + Sync + 'static {
    /// The loopback address the teacher's window opens.
    fn address(&self) -> SocketAddr;

    /// Whether closing now would cut students off: the server is shared or a
    /// session is running. `None` if the server cannot tell, which is treated
    /// as possibly busy.
    fn busy(&self) -> Option<bool>;

    /// Resolves when the teacher chooses Quit inside the app.
    fn stopped(&self) -> Task<'_>;

    fn shutdown(&self) -> Task<'_>;
}

impl Backend for RunningServer {
    fn address(&self) -> SocketAddr {
        self.address
    }

    fn busy(&self) -> Option<bool> {
        // `RunningServer` does not report this yet.
        None
    }

    fn stopped(&self) -> Task<'_> {
        Box::pin(RunningServer::stopped(self))
    }

    fn shutdown(&self) -> Task<'_> {
        Box::pin(RunningServer::shutdown(self))
    }
}
