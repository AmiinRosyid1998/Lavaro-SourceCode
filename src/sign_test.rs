//! Data uji dibuat sekali dengan OpenSSL memakai kunci sekali pakai; kunci privatnya tidak disimpan.
use super::*;
use crate::crx::unb64;

/// Kunci publik ECDSA P-256.
pub const EC: &str = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE3aKqLmSVGgUhOG1H7bYEnzvW/OANlL1YVXITRxwYcP9Du+PLVvTGlOjLyF4r47LfaBGhl/S7ZulAT4MVOu8Q6g==";
/// Paket CRX3 berisi "PK isi", ditandatangani RSA dan ECDSA. Id-nya milik kunci RSA.
pub const CRX: &str = "Q3IyNAMAAADuAgAAEqwECqYCMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEArOqSHWTcq0UUa54o0hrS+MaqSqT8st7ED0hVLcchVGsvwBWdSPtxpS132+QNDucomvikvWJw7nUjTLWtJBvBYnUssvJgDc5Wgf+LNYDyCxSNAwMgj3YxD37rXvrzpSaRclGDEntDm83xjP8wAdn3bbmdQGNMBJsj6M2HL+Xo8WZ1Q7nft2DPg3icfnkux7w2r6i5j2xoSJ2LNkVmFoiYBsEpTIac7PIJ1TfCPF+PBZYA/1X+rS1WWvH969XwfFpsqBiOPzwx3LVbFqLU8vh10I38G4OWGfCcm9HC4D9JA3bfG6rZhb8+JBk6iVPbXbhOpwAW9Lb1+9YcTgC339V4FQIDAQABEoACAzWv+vy6XXnUBxDNbLuRv7+sJJJaAUfPjZdYRh/jVCZRJn9wXWLRCTVqztQUD9HsZftmiN1yOf8UxADcfZag1thzGxtBwQmEjkhk5OYKZ7LVH/va49uBuD66fxdnViXCva7cafwBp79H0PFU62HAhmXvaDRNjEsxB9XjgxCArA6Vp+7Gl5rb3mP7c8WlbXXTLPuDZruOgZ/RveYxxeUNJA1G/P91ihI5FSdOxUrXGuSSis6K0gJK/5mdXArt6oxxZzuhDMwXSf+CmsIPM/7bJSJhjUd97pYVzpGXT6ujMFmHD0eUTFGBxHp1TU4AOCcOIv2wsir3CqYMhAAIKnoBaRqmAQpbMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE3aKqLmSVGgUhOG1H7bYEnzvW/OANlL1YVXITRxwYcP9Du+PLVvTGlOjLyF4r47LfaBGhl/S7ZulAT4MVOu8Q6hJHMEUCIQDDb+ZArYDEXzBH6SWPM25mN0xhz5GYq8eE/aKuVljBSgIgR0Ue8d+siVlR2J4R3MsoD9kqh3hjNuAN52m0HnFu9juC8QQSChBxgVOZKd1sXC1kkX/a1mINUEsgaXNp";
/// Paket yang sama, tetapi id-nya milik kunci ECDSA.
pub const CRX_EC: &str = "Q3IyNAMAAADuAgAAEqwECqYCMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEArOqSHWTcq0UUa54o0hrS+MaqSqT8st7ED0hVLcchVGsvwBWdSPtxpS132+QNDucomvikvWJw7nUjTLWtJBvBYnUssvJgDc5Wgf+LNYDyCxSNAwMgj3YxD37rXvrzpSaRclGDEntDm83xjP8wAdn3bbmdQGNMBJsj6M2HL+Xo8WZ1Q7nft2DPg3icfnkux7w2r6i5j2xoSJ2LNkVmFoiYBsEpTIac7PIJ1TfCPF+PBZYA/1X+rS1WWvH969XwfFpsqBiOPzwx3LVbFqLU8vh10I38G4OWGfCcm9HC4D9JA3bfG6rZhb8+JBk6iVPbXbhOpwAW9Lb1+9YcTgC339V4FQIDAQABEoACf9fCT7YRPjMgcrhxZGV9781qLjju99yt/HEAeFq1jxkZwXwZo2fuWN8x97WmtSAyCMHm9yHL+dV1dVJW331swnnrMHUeOGYnJRTVGomUstHueKsRTZ5xqSbuIOBCU8O1jqR1SnHUspmMQ9HbPh3ZXsv1Rbo+DIM6mEXQ9S01nAoOTjYJ6gxskeUqi4dA+2X0s7Mlfe7LWNTA9EQX4+OVmuX41QSiCV8+lxh0EKY8fSd9cQi9r3jn0Y5M41LqRcIK84mFnYgsYV7cnWDqofWT++PnzTF6AiiVy+NV3amJhp5BWUQ0481V+JMSA5Mntn655MsXyD1r7YivjAmSfooHyBqmAQpbMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE3aKqLmSVGgUhOG1H7bYEnzvW/OANlL1YVXITRxwYcP9Du+PLVvTGlOjLyF4r47LfaBGhl/S7ZulAT4MVOu8Q6hJHMEUCIQCklxMClykAmILm6IbzyVss0Obnt3WnSGdOUkRe5FHObQIgH29vt+f1J8Bl/lmEJdROB7uQ+Py1LC1nXntOos3u8c+C8QQSChCMWXF0h59lcgUquQZ7mr6NUEsgaXNp";
/// Tanda tangan pembaruan 9.1.0 dengan isi "ISI INSTALLER".
pub const UPDATE: &str = "MEUCIHjkiYq3Rkt+MadIJ2Iet9WVzH1ReIZoN71vCaj1UX6EAiEAw1P8p/zfi3gIVhdyk+fcJPOkWmHG1e35SKGG0LiC0H8=";

#[test]
fn tanda_tangan_ecdsa() {
    let (key, sig) = (unb64(EC).unwrap(), unb64(UPDATE).unwrap());
    let sha: String = crate::google::sha256(b"ISI INSTALLER").iter().map(|b| format!("{b:02x}")).collect();
    let msg = format!("Lavaro update\n9.1.0\n{sha}\n");
    let (a, b) = msg.as_bytes().split_at(7);
    assert!(verify(Kind::Ecdsa, &key, &[a, b], &sig));
    assert!(!verify(Kind::Ecdsa, &key, &[a], &sig));
    assert!(!verify(Kind::Rsa, &key, &[a, b], &sig));
    assert!(!verify(Kind::Ecdsa, &key[1..], &[a, b], &sig) && !verify(Kind::Ecdsa, &[], &[a, b], &sig));
    for n in 0..sig.len() {
        assert!(!verify(Kind::Ecdsa, &key, &[a, b], &sig[..n]));
        let mut bad = sig.clone();
        bad[n] ^= 1;
        assert!(!verify(Kind::Ecdsa, &key, &[a, b], &bad));
    }
}
