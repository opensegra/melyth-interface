use objc2_quartz_core::CATransaction;

pub fn shown_at_once<Done>(changed: impl FnOnce() -> Done) -> Done {
    CATransaction::begin();
    CATransaction::setDisableActions(true);

    let done = changed();

    CATransaction::commit();

    done
}

pub struct HeldLayerTransaction(());

impl HeldLayerTransaction {
    pub fn begun() -> Self {
        CATransaction::begin();
        CATransaction::setDisableActions(true);

        Self(())
    }
}

impl Drop for HeldLayerTransaction {
    fn drop(&mut self) {
        CATransaction::commit();
    }
}
