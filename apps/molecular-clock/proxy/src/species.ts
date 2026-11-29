/** Ensembl production names. The reference species comes first. Keep in sync with `SpeciesSet`. */
const MAMMALS = [
  "homo_sapiens",
  "pan_troglodytes",
  "macaca_mulatta",
  "mus_musculus",
  "rattus_norvegicus",
  "canis_lupus_familiaris",
  "bos_taurus",
  "monodelphis_domestica",
];

export const SPECIES_SETS: Record<string, string[]> = {
  mammals: MAMMALS,
  vertebrates: [...MAMMALS, "gallus_gallus", "danio_rerio"],
};

export const REFERENCE_SPECIES = "homo_sapiens";
