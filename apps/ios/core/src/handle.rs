use crate::frame::Frame;
use crate::session::Session;

pub struct Handle {
    pub session: Session,
}

impl Handle {
    pub fn new(session: Session) -> Self {
        Self { session }
    }

    pub fn poll_prediction(&mut self) -> Option<Frame> {
        self.session.poll_prediction()
    }

    pub fn poll_rescoring(&mut self) -> Option<Frame> {
        self.session.poll_rescoring()
    }

    pub fn operate(&mut self, operate: impl FnOnce(&mut Session) -> Frame) -> Frame {
        self.session.poll_glosses();
        operate(&mut self.session)
    }
}
