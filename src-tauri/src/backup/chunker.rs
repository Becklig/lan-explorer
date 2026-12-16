use fastcdc::v2020::FastCDC;

/// Tailles des blocs : minimum 64 Ko, moyenne 256 Ko, maximum 1 Mo.
const MIN: u32 = 64 * 1024;
const AVG: u32 = 256 * 1024;
const MAX: u32 = 1024 * 1024;

/// Un fichier est lu par segments de 64 Mo pour borner la mémoire utilisée.
pub const SEGMENT: usize = 64 * 1024 * 1024;

/// Découpe un segment en blocs de contenu défini (fastcdc) : renvoie (début, longueur).
/// Un même contenu donne les mêmes blocs même s'il est décalé dans le fichier,
/// ce qui permet la déduplication.
pub fn split(segment: &[u8]) -> Vec<(usize, usize)> {
    FastCDC::new(segment, MIN, AVG, MAX)
        .map(|chunk| (chunk.offset, chunk.length))
        .collect()
}
