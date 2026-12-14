use qingjian_core::Contact;

use super::Session;
use crate::frame::{Frame, FrameCandidate};

impl Session {
    pub fn set_contacts(&mut self, contacts: &[Contact], details: bool) -> usize {
        let count = self.engine.set_contacts(contacts);
        self.contact_details = details;
        self.after_contact = None;
        count
    }

    pub(super) fn offer_contact(&mut self, name: &str, frame: &mut Frame) {
        if !self.contact_details || !self.engine.composition().is_empty() {
            return;
        }
        let details = self.engine.contact_details(name).to_vec();
        if details.is_empty() {
            return;
        }
        for detail in details {
            frame.candidates.push(FrameCandidate::plain(&detail));
            self.completions.push((0, detail));
        }
        self.after_contact = Some(name.to_owned());
    }
}
