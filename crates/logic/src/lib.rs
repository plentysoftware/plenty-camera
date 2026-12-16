//! Plenty Camera's app logic without screens: what's kept and the takeover ([`keep`]), the viewfinder's state
//! ([`view`]), what a scanned code's card says and does ([`scan`]), Camera's own Settings pages ([`pages`]), and the file
//! Transfer between devices sends ([`transfer`]).

pub mod keep;
pub mod pages;
pub mod scan;
pub mod transfer;
pub mod view;
pub mod words;
