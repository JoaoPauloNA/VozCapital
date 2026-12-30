//! A temporary, per-process Electron accessibility tree, never a TCC grant.
pub trait Tree {
    type Element;
    fn same_target(&self) -> bool;
    fn focused(&self) -> Option<Self::Element>;
    fn enabled(&self) -> Option<bool>;
    fn set(&self, value: bool) -> bool;
}
pub struct Lease<T: Tree>(T);
impl<T: Tree> Drop for Lease<T> {
    fn drop(&mut self) {
        if self.0.enabled() == Some(true) {
            let _ = self.0.set(false);
        }
    }
}
pub fn acquire<T: Tree>(app: T) -> Result<(T::Element, Option<Lease<T>>), String> {
    if !app.same_target() {
        return Err("Foco ou permissão mudou.".into());
    }
    if let Some(el) = app.focused() {
        return Ok((el, None));
    }
    let error = "Codex não informou o editor focado. Clique na caixa vazia e tente novamente.";
    if !app.same_target() || app.enabled() != Some(false) || !app.same_target() || !app.set(true) {
        return Err(error.into());
    }
    let lease = Lease(app);
    for _ in 0..6 {
        if !lease.0.same_target() {
            return Err("Destino alterado.".into());
        }
        if let Some(el) = lease.0.focused() {
            return Ok((el, Some(lease)));
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    Err(error.into())
}
