use crate::OntologyRegistryError;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq, Eq, Clone, Hash, Default, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Version {
    #[default]
    Latest,
    Declared(String),
}

impl From<&str> for Version {
    fn from(value: &str) -> Self {
        Version::Declared(value.to_string())
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Version::Latest => f.write_str("latest"),
            Version::Declared(v) => f.write_str(v),
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy, Hash, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileType {
    Json,
    Obo,
    Owl,
}

impl FileType {
    pub fn as_file_ending(&self) -> &'static str {
        match self {
            FileType::Json => ".json",
            FileType::Obo => ".obo",
            FileType::Owl => ".owl",
        }
    }
    pub fn from_file_ending(filename: &str) -> Result<FileType, OntologyRegistryError> {
        match filename {
            f if f == FileType::Json.as_file_ending() => Ok(FileType::Json),
            f if f == FileType::Obo.as_file_ending() => Ok(FileType::Obo),
            f if f == FileType::Owl.as_file_ending() => Ok(FileType::Owl),
            _ => Err(OntologyRegistryError::CantParseFileFormat {
                raw_format: filename.to_string(),
            }),
        }
    }

    pub fn all() -> Vec<FileType> {
        vec![FileType::Json, FileType::Obo, FileType::Owl]
    }
}

impl Display for FileType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_file_ending())
    }
}

#[derive(Debug, PartialEq, Clone, Copy, Hash, Eq, Serialize, Deserialize)]
#[allow(non_camel_case_types)]
/// This enum contains ontologies that have been validated to work with ontology registry. Others might also work.
///
/// Every variant has been downloaded as `Version::Latest` in the formats listed by
/// [`SupportedOntology::file_types`]; variants without a note support OWL, OBO and JSON.
pub enum SupportedOntology {
    /// Alzheimer's Disease Ontology
    ///
    /// Only supports OWL
    ADO,
    /// African Population Ontology
    ///
    /// Only supports OWL
    AFPO,
    /// Agronomy Ontology
    ///
    /// Only supports OWL
    AGRO,
    /// Ontology for the Anatomy of the Insect SkeletoMuscular system (AISM)
    AISM,
    /// The Amphioxus Development and Anatomy Ontology
    ///
    /// Only supports OWL and OBO
    AMPHX,
    /// Ascomycete phenotype ontology
    ///
    /// Only supports OWL and OBO
    APO,
    /// Apollo Structured Vocabulary
    ///
    /// Only supports OWL and OBO
    APOLLO_SV,
    /// Antibiotic Resistance Ontology
    ///
    /// Only supports OWL and OBO
    ARO,
    /// Biological Collections Ontology
    ///
    /// Only supports OWL
    BCO,
    /// Basic Formal Ontology
    ///
    /// Only supports OWL and OBO
    BFO,
    /// Biomarker Ontology
    ///
    /// Only supports OWL
    BMONT,
    /// Biological Spatial Ontology
    BSPO,
    /// BRENDA tissue / enzyme source
    BTO,
    /// Comparative Data Analysis Ontology
    ///
    /// Only supports OWL
    CDAO,
    /// Compositional Dietary Nutrition Ontology
    ///
    /// Only supports OWL and OBO
    CDNO,
    /// Chemical Information Ontology
    ///
    /// Only supports OWL
    CHEMINF,
    /// CHEBI Integrated Role Ontology
    ///
    /// Only supports OWL and OBO
    CHIRO,
    /// Chemical Methods Ontology
    CHMO,
    /// Coronavirus Infectious Disease Ontology
    ///
    /// Only supports OWL
    CIDO,
    /// Confidence Information Ontology
    ///
    /// Only supports OWL and OBO
    CIO,
    /// Cell Ontology
    CL,
    /// Collembola Anatomy Ontology
    CLAO,
    /// Cell Line Ontology
    ///
    /// Only supports OWL
    CLO,
    /// Clytia hemisphaerica Development and Anatomy Ontology
    ///
    /// Only supports OWL and OBO
    CLYH,
    /// Clinical Metadata Exploration Ontology
    ///
    /// Only supports OWL
    CMEO,
    /// Core Ontology for Biology and Biomedicine
    ///
    /// Only supports OWL
    COB,
    /// Coleoptera Anatomy Ontology (COLAO)
    ///
    /// Only supports OWL and OBO
    COLAO,
    /// Contributor Role Ontology
    ///
    /// Only supports OWL and OBO
    CRO,
    /// Ctenophore Ontology
    ///
    /// Only supports OWL and OBO
    CTENO,
    /// CTO: Core Ontology of Clinical Trials
    ///
    /// Only supports OWL
    CTO,
    /// Cardiovascular Disease Ontology
    ///
    /// Only supports OWL
    CVDO,
    /// Dictyostelium discoideum anatomy
    ///
    /// Only supports OWL and OBO
    DDANAT,
    /// Dictyostelium discoideum phenotype ontology
    DDPHENO,
    /// Drug-drug Interaction and Drug-drug Interaction Evidence Ontology
    ///
    /// Only supports OWL
    DIDEO,
    /// Disease Drivers Ontology
    ///
    /// Only supports OWL
    DISDRIV,
    /// Human Disease Ontology
    DOID,
    /// Drosophila Phenotype Ontology
    DPO,
    /// The Drug Ontology
    DRON,
    /// Data Use Ontology
    ///
    /// Only supports OWL
    DUO,
    /// The Echinoderm Anatomy and Development Ontology
    ///
    /// Only supports OWL and OBO
    ECAO,
    /// Evidence and Conclusion Ontology
    ///
    /// Only supports OWL and OBO
    ECO,
    /// An ontology of core ecological entities
    ECOCORE,
    /// Environmental conditions, treatments and exposures ontology
    ECTO,
    /// Mouse Developmental Anatomy Ontology
    ///
    /// Only supports OWL and OBO
    EMAPA,
    /// Emotion Response Ontology
    ///
    /// Only supports OWL and OBO
    EMRO,
    /// Environment Ontology
    ENVO,
    /// Epilepsy Ontology
    ///
    /// Only supports OWL
    EPIO,
    /// Exercise Medicine Ontology
    ///
    /// Only supports OWL and OBO
    EXMO,
    /// Exposure ontology
    ///
    /// Only supports OWL and OBO
    EXO,
    /// Fungal gross anatomy
    ///
    /// Only supports OWL and OBO
    FAO,
    /// Biological Imaging Methods Ontology
    ///
    /// Only supports OWL and OBO
    FBBI,
    /// Drosophila gross anatomy
    FBBT,
    /// FlyBase Controlled Vocabulary
    FBCV,
    /// Drosophila development
    FBDV,
    /// Flora Phenotype Ontology
    ///
    /// Only supports OWL
    FLOPO,
    /// Food-Biomarker Ontology
    ///
    /// Only supports OWL
    FOBI,
    /// Food Ontology
    ///
    /// Only supports OWL and OBO
    FOODON,
    /// FuTRES Ontology of Vertebrate Traits
    ///
    /// Only supports OWL and OBO
    FOVT,
    /// Fission Yeast Phenotype Ontology
    FYPO,
    /// Plant Gall Ontology
    GALLONT,
    /// Genomics Cohorts Knowledge Ontology
    ///
    /// Only supports OWL
    GECKO,
    /// Genomic Epidemiology Ontology
    ///
    /// Only supports OWL
    GENEPIO,
    /// Genotype Ontology
    GENO,
    /// Geographical Entity Ontology
    ///
    /// Only supports OWL
    GEO,
    /// Glycan Naming and Subsumption Ontology (GNOme)
    GNO,
    /// Gene Ontology
    GO,
    /// Gender, Sex, and Sexual Orientation (GSSO) ontology
    GSSO,
    /// Human Ancestry Ontology
    ///
    /// Only supports OWL
    HANCESTRO,
    /// Hymenoptera Anatomy Ontology
    ///
    /// Only supports OWL and OBO
    HAO,
    /// Homology Ontology
    ///
    /// Only supports OWL
    HOM,
    /// Human Phenotype Ontology (HPO)
    HP,
    /// Human Developmental Stages
    HSAPDV,
    /// Health Surveillance Ontology
    ///
    /// Only supports OWL
    HSO,
    /// Hypertension Ontology
    ///
    /// Only supports OWL
    HTN,
    /// Information Artifact Ontology
    ///
    /// Only supports OWL
    IAO,
    /// Integrative and Conjugative Element Ontology
    ///
    /// Only supports OWL
    ICEO,
    /// Informed Consent Ontology
    ///
    /// Only supports OWL
    ICO,
    /// Infectious Disease Ontology
    ///
    /// Only supports OWL
    IDO,
    /// Intrinsically Disordered Proteins Ontology
    IDPO,
    /// Interaction Network Ontology
    ///
    /// Only supports OWL
    INO,
    /// Kinetic Simulation Algorithm Ontology
    ///
    /// Only supports OWL
    KISAO,
    /// clinical LABoratory Ontology
    ///
    /// Only supports OWL
    LABO,
    /// Lepidoptera Anatomy Ontology
    ///
    /// Only supports OWL and OBO
    LEPAO,
    /// Mouse adult gross anatomy
    ///
    /// Only supports OWL and OBO
    MA,
    /// Medical Action Ontology
    MAXO,
    /// Microbial Conditions Ontology
    ///
    /// Only supports OWL and OBO
    MCO,
    /// Model Card Report Ontology
    ///
    /// Only supports OWL
    MCRO,
    /// Mental Functioning Ontology
    ///
    /// Only supports OWL
    MF,
    /// Emotion Ontology
    ///
    /// Only supports OWL
    MFOEM,
    /// Mental Disease Ontology
    ///
    /// Only supports OWL
    MFOMD,
    /// Molecular Interactions Controlled Vocabulary
    ///
    /// Only supports OWL and OBO
    MI,
    /// MIAPA Ontology
    ///
    /// Only supports OWL
    MIAPA,
    /// Mouse Developmental Stages
    MMUSDV,
    /// Protein modification
    ///
    /// Only supports OWL and OBO
    MOD,
    /// Mondo Disease Ontology
    MONDO,
    /// Molecular Process Ontology
    ///
    /// Only supports OWL and OBO
    MOP,
    /// Mammalian Phenotype Ontology
    MP,
    /// Mouse pathology ontology
    ///
    /// Only supports OWL and OBO
    MPATH,
    /// Minimum PDDI Information Ontology
    ///
    /// Only supports OWL
    MPIO,
    /// MHC Restriction Ontology
    ///
    /// Only supports OWL
    MRO,
    /// Mass spectrometry ontology
    ///
    /// Only supports OWL and OBO
    MS,
    /// Neuro Behavior Ontology
    NBO,
    /// NCBI organismal classification
    ///
    /// Only supports OWL and OBO
    NCBITAXON,
    /// NCI Thesaurus OBO Edition
    ///
    /// Only supports OWL and OBO
    NCIT,
    /// Non-Coding RNA Ontology
    ///
    /// Only supports OWL
    NCRO,
    /// Next Generation Biobanking Ontology
    ///
    /// Only supports OWL
    NGBO,
    /// NOMEN - A nomenclatural ontology for biological names
    ///
    /// Only supports OWL
    NOMEN,
    /// Ontology of Adverse Events
    ///
    /// Only supports OWL
    OAE,
    /// Ontology of Arthropod Circulatory Systems
    ///
    /// Only supports OWL
    OARCS,
    /// Ontology of Biological Attributes
    OBA,
    /// Ontology of Biological and Clinical Statistics
    ///
    /// Only supports OWL
    OBCS,
    /// Ontology for Biomedical Investigations
    ///
    /// Only supports OWL and OBO
    OBI,
    /// Ontology for Biobanking
    ///
    /// Only supports OWL
    OBIB,
    /// Occupation Ontology
    ///
    /// Only supports OWL
    OCCO,
    /// Ontology for General Medical Science
    ///
    /// Only supports OWL and OBO
    OGMS,
    /// Oral Health and Disease Ontology
    ///
    /// Only supports OWL
    OHD,
    /// Ontology of Host-Microbiome Interactions
    ///
    /// Only supports OWL
    OHMI,
    /// Ontology of Host Pathogen Interactions
    ///
    /// Only supports OWL
    OHPI,
    /// Ontology for MIRNA Target
    ///
    /// Only supports OWL
    OMIT,
    /// OBO Metadata Ontology
    OMO,
    /// Ontology of Microbial Phenotypes
    ///
    /// Only supports OWL and OBO
    OMP,
    /// Ontology for Modeling and Representation of Social Entities
    OMRSE,
    /// Ontology for Nutritional Epidemiology
    ///
    /// Only supports OWL
    ONE,
    /// Ontology for Nutritional Studies
    ///
    /// Only supports OWL
    ONS,
    /// Obstetric and Neonatal Ontology
    ///
    /// Only supports OWL
    ONTONEO,
    /// Ontology of Organizational Structures of Trauma centers and Trauma systems
    ///
    /// Only supports OWL
    OOSTT,
    /// Ontology for Parasite LifeCycle
    ///
    /// Only supports OWL
    OPL,
    /// Ontology of Precision Medicine and Investigation
    ///
    /// Only supports OWL
    OPMI,
    /// Ontology of RNA Sequencing
    ///
    /// Only supports OWL and OBO
    ORNASEQ,
    /// Ontology of Vaccine Adverse Events
    ///
    /// Only supports OWL
    OVAE,
    /// The Pain Ontology
    ///
    /// Only supports OWL and JSON
    PAIN,
    /// Phenotype And Trait Ontology
    PATO,
    /// Physiologically-Based Pharmacokinetic Ontology
    ///
    /// Only supports OWL and OBO
    PBPKO,
    /// Provisional Cell Ontology
    PCL,
    /// Population and Community Ontology
    ///
    /// Only supports OWL and OBO
    PCO,
    /// The Prescription of Drugs Ontology
    ///
    /// Only supports OWL
    PDRO,
    /// Plant Experimental Conditions Ontology
    ///
    /// Only supports OWL and OBO
    PECO,
    /// Pathogen Host Interaction Phenotype Ontology
    PHIPO,
    /// planaria-ontology
    PLANA,
    /// Planarian Phenotype Ontology
    PLANP,
    /// Plant Ontology
    ///
    /// Only supports OWL and OBO
    PO,
    /// Porifera Ontology
    ///
    /// Only supports OWL and OBO
    PORO,
    /// Plant Phenology Ontology
    ///
    /// Only supports OWL
    PPO,
    /// Precision Fermentation Ontology
    PREFER,
    /// Process Chemistry Ontology
    ///
    /// Only supports OWL
    PROCO,
    /// Performance Summary Display Ontology
    ///
    /// Only supports OWL
    PSDO,
    /// Plant Stress Ontology
    ///
    /// Only supports OWL and OBO
    PSO,
    /// Radiation Biology Ontology
    RBO,
    /// Relation Ontology
    RO,
    /// Name Reaction Ontology
    ///
    /// Only supports OWL and OBO
    RXNO,
    /// Systems Biology Ontology
    ///
    /// Only supports OWL and OBO
    SBO,
    /// Sickle Cell Disease Ontology
    ///
    /// Only supports OWL and OBO
    SCDO,
    /// Scientific Evidence and Provenance Information Ontology
    ///
    /// Only supports OWL
    SEPIO,
    /// Space Life Sciences Ontology
    SLSO,
    /// Sequence types and features ontology
    ///
    /// Only supports OWL and OBO
    SO,
    /// Spider Ontology
    ///
    /// Only supports OWL and OBO
    SPD,
    /// The Statistical Methods Ontology
    ///
    /// Only supports OWL and OBO
    STATO,
    /// Software ontology
    ///
    /// Only supports OWL and JSON
    SWO,
    /// Symptom Ontology
    SYMP,
    /// terms4FAIRskills
    T4FS,
    /// Taxonomic rank vocabulary
    ///
    /// Only supports OWL and OBO
    TAXRANK,
    /// Plant Trait Ontology
    ///
    /// Only supports OWL and OBO
    TO,
    /// Pathogen Transmission Ontology
    ///
    /// Only supports OWL and OBO
    TRANS,
    /// Teleost taxonomy ontology
    ///
    /// Only supports OWL and OBO
    TTO,
    /// Toxic Process Ontology
    ///
    /// Only supports OWL
    TXPO,
    /// Uberon multi-species anatomy ontology
    UBERON,
    /// Units of measurement ontology
    UO,
    /// Unified Phenotype Ontology (uPheno)
    UPHENO,
    /// Vertebrate Breed Ontology
    VBO,
    /// Vaccine Ontology
    ///
    /// Only supports OWL
    VO,
    /// Vertebrate trait ontology
    ///
    /// Only supports OWL and OBO
    VT,
    /// C. elegans Gross Anatomy Ontology
    WBBT,
    /// C. elegans development ontology
    WBLS,
    /// C. elegans phenotype
    WBPHENOTYPE,
    /// Xenopus Anatomy Ontology
    ///
    /// Only supports OWL and OBO
    XAO,
    /// HUPO-PSI cross-linking and derivatization reagents controlled vocabulary
    ///
    /// Only supports OWL and OBO
    XLMOD,
    /// Xenopus Phenotype Ontology
    XPO,
    /// Zebrafish Experimental Conditions Ontology
    ZECO,
    /// Zebrafish anatomy and development ontology
    ZFA,
    /// Zebrafish developmental stages ontology
    ZFS,
    /// Zebrafish Phenotype Ontology
    ///
    /// Only supports OWL and OBO
    ZP,
}

impl SupportedOntology {
    /// Every supported ontology, in alphabetical order of its ID.
    pub const ALL: &'static [SupportedOntology] = &[
        SupportedOntology::ADO,
        SupportedOntology::AFPO,
        SupportedOntology::AGRO,
        SupportedOntology::AISM,
        SupportedOntology::AMPHX,
        SupportedOntology::APO,
        SupportedOntology::APOLLO_SV,
        SupportedOntology::ARO,
        SupportedOntology::BCO,
        SupportedOntology::BFO,
        SupportedOntology::BMONT,
        SupportedOntology::BSPO,
        SupportedOntology::BTO,
        SupportedOntology::CDAO,
        SupportedOntology::CDNO,
        SupportedOntology::CHEMINF,
        SupportedOntology::CHIRO,
        SupportedOntology::CHMO,
        SupportedOntology::CIDO,
        SupportedOntology::CIO,
        SupportedOntology::CL,
        SupportedOntology::CLAO,
        SupportedOntology::CLO,
        SupportedOntology::CLYH,
        SupportedOntology::CMEO,
        SupportedOntology::COB,
        SupportedOntology::COLAO,
        SupportedOntology::CRO,
        SupportedOntology::CTENO,
        SupportedOntology::CTO,
        SupportedOntology::CVDO,
        SupportedOntology::DDANAT,
        SupportedOntology::DDPHENO,
        SupportedOntology::DIDEO,
        SupportedOntology::DISDRIV,
        SupportedOntology::DOID,
        SupportedOntology::DPO,
        SupportedOntology::DRON,
        SupportedOntology::DUO,
        SupportedOntology::ECAO,
        SupportedOntology::ECO,
        SupportedOntology::ECOCORE,
        SupportedOntology::ECTO,
        SupportedOntology::EMAPA,
        SupportedOntology::EMRO,
        SupportedOntology::ENVO,
        SupportedOntology::EPIO,
        SupportedOntology::EXMO,
        SupportedOntology::EXO,
        SupportedOntology::FAO,
        SupportedOntology::FBBI,
        SupportedOntology::FBBT,
        SupportedOntology::FBCV,
        SupportedOntology::FBDV,
        SupportedOntology::FLOPO,
        SupportedOntology::FOBI,
        SupportedOntology::FOODON,
        SupportedOntology::FOVT,
        SupportedOntology::FYPO,
        SupportedOntology::GALLONT,
        SupportedOntology::GECKO,
        SupportedOntology::GENEPIO,
        SupportedOntology::GENO,
        SupportedOntology::GEO,
        SupportedOntology::GNO,
        SupportedOntology::GO,
        SupportedOntology::GSSO,
        SupportedOntology::HANCESTRO,
        SupportedOntology::HAO,
        SupportedOntology::HOM,
        SupportedOntology::HP,
        SupportedOntology::HSAPDV,
        SupportedOntology::HSO,
        SupportedOntology::HTN,
        SupportedOntology::IAO,
        SupportedOntology::ICEO,
        SupportedOntology::ICO,
        SupportedOntology::IDO,
        SupportedOntology::IDPO,
        SupportedOntology::INO,
        SupportedOntology::KISAO,
        SupportedOntology::LABO,
        SupportedOntology::LEPAO,
        SupportedOntology::MA,
        SupportedOntology::MAXO,
        SupportedOntology::MCO,
        SupportedOntology::MCRO,
        SupportedOntology::MF,
        SupportedOntology::MFOEM,
        SupportedOntology::MFOMD,
        SupportedOntology::MI,
        SupportedOntology::MIAPA,
        SupportedOntology::MMUSDV,
        SupportedOntology::MOD,
        SupportedOntology::MONDO,
        SupportedOntology::MOP,
        SupportedOntology::MP,
        SupportedOntology::MPATH,
        SupportedOntology::MPIO,
        SupportedOntology::MRO,
        SupportedOntology::MS,
        SupportedOntology::NBO,
        SupportedOntology::NCBITAXON,
        SupportedOntology::NCIT,
        SupportedOntology::NCRO,
        SupportedOntology::NGBO,
        SupportedOntology::NOMEN,
        SupportedOntology::OAE,
        SupportedOntology::OARCS,
        SupportedOntology::OBA,
        SupportedOntology::OBCS,
        SupportedOntology::OBI,
        SupportedOntology::OBIB,
        SupportedOntology::OCCO,
        SupportedOntology::OGMS,
        SupportedOntology::OHD,
        SupportedOntology::OHMI,
        SupportedOntology::OHPI,
        SupportedOntology::OMIT,
        SupportedOntology::OMO,
        SupportedOntology::OMP,
        SupportedOntology::OMRSE,
        SupportedOntology::ONE,
        SupportedOntology::ONS,
        SupportedOntology::ONTONEO,
        SupportedOntology::OOSTT,
        SupportedOntology::OPL,
        SupportedOntology::OPMI,
        SupportedOntology::ORNASEQ,
        SupportedOntology::OVAE,
        SupportedOntology::PAIN,
        SupportedOntology::PATO,
        SupportedOntology::PBPKO,
        SupportedOntology::PCL,
        SupportedOntology::PCO,
        SupportedOntology::PDRO,
        SupportedOntology::PECO,
        SupportedOntology::PHIPO,
        SupportedOntology::PLANA,
        SupportedOntology::PLANP,
        SupportedOntology::PO,
        SupportedOntology::PORO,
        SupportedOntology::PPO,
        SupportedOntology::PREFER,
        SupportedOntology::PROCO,
        SupportedOntology::PSDO,
        SupportedOntology::PSO,
        SupportedOntology::RBO,
        SupportedOntology::RO,
        SupportedOntology::RXNO,
        SupportedOntology::SBO,
        SupportedOntology::SCDO,
        SupportedOntology::SEPIO,
        SupportedOntology::SLSO,
        SupportedOntology::SO,
        SupportedOntology::SPD,
        SupportedOntology::STATO,
        SupportedOntology::SWO,
        SupportedOntology::SYMP,
        SupportedOntology::T4FS,
        SupportedOntology::TAXRANK,
        SupportedOntology::TO,
        SupportedOntology::TRANS,
        SupportedOntology::TTO,
        SupportedOntology::TXPO,
        SupportedOntology::UBERON,
        SupportedOntology::UO,
        SupportedOntology::UPHENO,
        SupportedOntology::VBO,
        SupportedOntology::VO,
        SupportedOntology::VT,
        SupportedOntology::WBBT,
        SupportedOntology::WBLS,
        SupportedOntology::WBPHENOTYPE,
        SupportedOntology::XAO,
        SupportedOntology::XLMOD,
        SupportedOntology::XPO,
        SupportedOntology::ZECO,
        SupportedOntology::ZFA,
        SupportedOntology::ZFS,
        SupportedOntology::ZP,
    ];

    /// The OBO Foundry ID of the ontology, e.g. `"hp"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            SupportedOntology::ADO => "ado",
            SupportedOntology::AFPO => "afpo",
            SupportedOntology::AGRO => "agro",
            SupportedOntology::AISM => "aism",
            SupportedOntology::AMPHX => "amphx",
            SupportedOntology::APO => "apo",
            SupportedOntology::APOLLO_SV => "apollo_sv",
            SupportedOntology::ARO => "aro",
            SupportedOntology::BCO => "bco",
            SupportedOntology::BFO => "bfo",
            SupportedOntology::BMONT => "bmont",
            SupportedOntology::BSPO => "bspo",
            SupportedOntology::BTO => "bto",
            SupportedOntology::CDAO => "cdao",
            SupportedOntology::CDNO => "cdno",
            SupportedOntology::CHEMINF => "cheminf",
            SupportedOntology::CHIRO => "chiro",
            SupportedOntology::CHMO => "chmo",
            SupportedOntology::CIDO => "cido",
            SupportedOntology::CIO => "cio",
            SupportedOntology::CL => "cl",
            SupportedOntology::CLAO => "clao",
            SupportedOntology::CLO => "clo",
            SupportedOntology::CLYH => "clyh",
            SupportedOntology::CMEO => "cmeo",
            SupportedOntology::COB => "cob",
            SupportedOntology::COLAO => "colao",
            SupportedOntology::CRO => "cro",
            SupportedOntology::CTENO => "cteno",
            SupportedOntology::CTO => "cto",
            SupportedOntology::CVDO => "cvdo",
            SupportedOntology::DDANAT => "ddanat",
            SupportedOntology::DDPHENO => "ddpheno",
            SupportedOntology::DIDEO => "dideo",
            SupportedOntology::DISDRIV => "disdriv",
            SupportedOntology::DOID => "doid",
            SupportedOntology::DPO => "dpo",
            SupportedOntology::DRON => "dron",
            SupportedOntology::DUO => "duo",
            SupportedOntology::ECAO => "ecao",
            SupportedOntology::ECO => "eco",
            SupportedOntology::ECOCORE => "ecocore",
            SupportedOntology::ECTO => "ecto",
            SupportedOntology::EMAPA => "emapa",
            SupportedOntology::EMRO => "emro",
            SupportedOntology::ENVO => "envo",
            SupportedOntology::EPIO => "epio",
            SupportedOntology::EXMO => "exmo",
            SupportedOntology::EXO => "exo",
            SupportedOntology::FAO => "fao",
            SupportedOntology::FBBI => "fbbi",
            SupportedOntology::FBBT => "fbbt",
            SupportedOntology::FBCV => "fbcv",
            SupportedOntology::FBDV => "fbdv",
            SupportedOntology::FLOPO => "flopo",
            SupportedOntology::FOBI => "fobi",
            SupportedOntology::FOODON => "foodon",
            SupportedOntology::FOVT => "fovt",
            SupportedOntology::FYPO => "fypo",
            SupportedOntology::GALLONT => "gallont",
            SupportedOntology::GECKO => "gecko",
            SupportedOntology::GENEPIO => "genepio",
            SupportedOntology::GENO => "geno",
            SupportedOntology::GEO => "geo",
            SupportedOntology::GNO => "gno",
            SupportedOntology::GO => "go",
            SupportedOntology::GSSO => "gsso",
            SupportedOntology::HANCESTRO => "hancestro",
            SupportedOntology::HAO => "hao",
            SupportedOntology::HOM => "hom",
            SupportedOntology::HP => "hp",
            SupportedOntology::HSAPDV => "hsapdv",
            SupportedOntology::HSO => "hso",
            SupportedOntology::HTN => "htn",
            SupportedOntology::IAO => "iao",
            SupportedOntology::ICEO => "iceo",
            SupportedOntology::ICO => "ico",
            SupportedOntology::IDO => "ido",
            SupportedOntology::IDPO => "idpo",
            SupportedOntology::INO => "ino",
            SupportedOntology::KISAO => "kisao",
            SupportedOntology::LABO => "labo",
            SupportedOntology::LEPAO => "lepao",
            SupportedOntology::MA => "ma",
            SupportedOntology::MAXO => "maxo",
            SupportedOntology::MCO => "mco",
            SupportedOntology::MCRO => "mcro",
            SupportedOntology::MF => "mf",
            SupportedOntology::MFOEM => "mfoem",
            SupportedOntology::MFOMD => "mfomd",
            SupportedOntology::MI => "mi",
            SupportedOntology::MIAPA => "miapa",
            SupportedOntology::MMUSDV => "mmusdv",
            SupportedOntology::MOD => "mod",
            SupportedOntology::MONDO => "mondo",
            SupportedOntology::MOP => "mop",
            SupportedOntology::MP => "mp",
            SupportedOntology::MPATH => "mpath",
            SupportedOntology::MPIO => "mpio",
            SupportedOntology::MRO => "mro",
            SupportedOntology::MS => "ms",
            SupportedOntology::NBO => "nbo",
            SupportedOntology::NCBITAXON => "ncbitaxon",
            SupportedOntology::NCIT => "ncit",
            SupportedOntology::NCRO => "ncro",
            SupportedOntology::NGBO => "ngbo",
            SupportedOntology::NOMEN => "nomen",
            SupportedOntology::OAE => "oae",
            SupportedOntology::OARCS => "oarcs",
            SupportedOntology::OBA => "oba",
            SupportedOntology::OBCS => "obcs",
            SupportedOntology::OBI => "obi",
            SupportedOntology::OBIB => "obib",
            SupportedOntology::OCCO => "occo",
            SupportedOntology::OGMS => "ogms",
            SupportedOntology::OHD => "ohd",
            SupportedOntology::OHMI => "ohmi",
            SupportedOntology::OHPI => "ohpi",
            SupportedOntology::OMIT => "omit",
            SupportedOntology::OMO => "omo",
            SupportedOntology::OMP => "omp",
            SupportedOntology::OMRSE => "omrse",
            SupportedOntology::ONE => "one",
            SupportedOntology::ONS => "ons",
            SupportedOntology::ONTONEO => "ontoneo",
            SupportedOntology::OOSTT => "oostt",
            SupportedOntology::OPL => "opl",
            SupportedOntology::OPMI => "opmi",
            SupportedOntology::ORNASEQ => "ornaseq",
            SupportedOntology::OVAE => "ovae",
            SupportedOntology::PAIN => "pain",
            SupportedOntology::PATO => "pato",
            SupportedOntology::PBPKO => "pbpko",
            SupportedOntology::PCL => "pcl",
            SupportedOntology::PCO => "pco",
            SupportedOntology::PDRO => "pdro",
            SupportedOntology::PECO => "peco",
            SupportedOntology::PHIPO => "phipo",
            SupportedOntology::PLANA => "plana",
            SupportedOntology::PLANP => "planp",
            SupportedOntology::PO => "po",
            SupportedOntology::PORO => "poro",
            SupportedOntology::PPO => "ppo",
            SupportedOntology::PREFER => "prefer",
            SupportedOntology::PROCO => "proco",
            SupportedOntology::PSDO => "psdo",
            SupportedOntology::PSO => "pso",
            SupportedOntology::RBO => "rbo",
            SupportedOntology::RO => "ro",
            SupportedOntology::RXNO => "rxno",
            SupportedOntology::SBO => "sbo",
            SupportedOntology::SCDO => "scdo",
            SupportedOntology::SEPIO => "sepio",
            SupportedOntology::SLSO => "slso",
            SupportedOntology::SO => "so",
            SupportedOntology::SPD => "spd",
            SupportedOntology::STATO => "stato",
            SupportedOntology::SWO => "swo",
            SupportedOntology::SYMP => "symp",
            SupportedOntology::T4FS => "t4fs",
            SupportedOntology::TAXRANK => "taxrank",
            SupportedOntology::TO => "to",
            SupportedOntology::TRANS => "trans",
            SupportedOntology::TTO => "tto",
            SupportedOntology::TXPO => "txpo",
            SupportedOntology::UBERON => "uberon",
            SupportedOntology::UO => "uo",
            SupportedOntology::UPHENO => "upheno",
            SupportedOntology::VBO => "vbo",
            SupportedOntology::VO => "vo",
            SupportedOntology::VT => "vt",
            SupportedOntology::WBBT => "wbbt",
            SupportedOntology::WBLS => "wbls",
            SupportedOntology::WBPHENOTYPE => "wbphenotype",
            SupportedOntology::XAO => "xao",
            SupportedOntology::XLMOD => "xlmod",
            SupportedOntology::XPO => "xpo",
            SupportedOntology::ZECO => "zeco",
            SupportedOntology::ZFA => "zfa",
            SupportedOntology::ZFS => "zfs",
            SupportedOntology::ZP => "zp",
        }
    }

    /// The file types that have been validated for this ontology.
    pub fn file_types(&self) -> &'static [FileType] {
        match self {
            SupportedOntology::AISM
            | SupportedOntology::BSPO
            | SupportedOntology::BTO
            | SupportedOntology::CHMO
            | SupportedOntology::CL
            | SupportedOntology::CLAO
            | SupportedOntology::DDPHENO
            | SupportedOntology::DOID
            | SupportedOntology::DPO
            | SupportedOntology::DRON
            | SupportedOntology::ECOCORE
            | SupportedOntology::ECTO
            | SupportedOntology::ENVO
            | SupportedOntology::FBBT
            | SupportedOntology::FBCV
            | SupportedOntology::FBDV
            | SupportedOntology::FYPO
            | SupportedOntology::GALLONT
            | SupportedOntology::GENO
            | SupportedOntology::GNO
            | SupportedOntology::GO
            | SupportedOntology::GSSO
            | SupportedOntology::HP
            | SupportedOntology::HSAPDV
            | SupportedOntology::IDPO
            | SupportedOntology::MAXO
            | SupportedOntology::MMUSDV
            | SupportedOntology::MONDO
            | SupportedOntology::MP
            | SupportedOntology::NBO
            | SupportedOntology::OBA
            | SupportedOntology::OMO
            | SupportedOntology::OMRSE
            | SupportedOntology::PATO
            | SupportedOntology::PCL
            | SupportedOntology::PHIPO
            | SupportedOntology::PLANA
            | SupportedOntology::PLANP
            | SupportedOntology::PREFER
            | SupportedOntology::RBO
            | SupportedOntology::RO
            | SupportedOntology::SLSO
            | SupportedOntology::SYMP
            | SupportedOntology::T4FS
            | SupportedOntology::UBERON
            | SupportedOntology::UO
            | SupportedOntology::UPHENO
            | SupportedOntology::VBO
            | SupportedOntology::WBBT
            | SupportedOntology::WBLS
            | SupportedOntology::WBPHENOTYPE
            | SupportedOntology::XPO
            | SupportedOntology::ZECO
            | SupportedOntology::ZFA
            | SupportedOntology::ZFS => &[FileType::Owl, FileType::Obo, FileType::Json],
            SupportedOntology::PAIN | SupportedOntology::SWO => &[FileType::Owl, FileType::Json],
            SupportedOntology::AMPHX
            | SupportedOntology::APO
            | SupportedOntology::APOLLO_SV
            | SupportedOntology::ARO
            | SupportedOntology::BFO
            | SupportedOntology::CDNO
            | SupportedOntology::CHIRO
            | SupportedOntology::CIO
            | SupportedOntology::CLYH
            | SupportedOntology::COLAO
            | SupportedOntology::CRO
            | SupportedOntology::CTENO
            | SupportedOntology::DDANAT
            | SupportedOntology::ECAO
            | SupportedOntology::ECO
            | SupportedOntology::EMAPA
            | SupportedOntology::EMRO
            | SupportedOntology::EXMO
            | SupportedOntology::EXO
            | SupportedOntology::FAO
            | SupportedOntology::FBBI
            | SupportedOntology::FOODON
            | SupportedOntology::FOVT
            | SupportedOntology::HAO
            | SupportedOntology::LEPAO
            | SupportedOntology::MA
            | SupportedOntology::MCO
            | SupportedOntology::MI
            | SupportedOntology::MOD
            | SupportedOntology::MOP
            | SupportedOntology::MPATH
            | SupportedOntology::MS
            | SupportedOntology::NCBITAXON
            | SupportedOntology::NCIT
            | SupportedOntology::OBI
            | SupportedOntology::OGMS
            | SupportedOntology::OMP
            | SupportedOntology::ORNASEQ
            | SupportedOntology::PBPKO
            | SupportedOntology::PCO
            | SupportedOntology::PECO
            | SupportedOntology::PO
            | SupportedOntology::PORO
            | SupportedOntology::PSO
            | SupportedOntology::RXNO
            | SupportedOntology::SBO
            | SupportedOntology::SCDO
            | SupportedOntology::SO
            | SupportedOntology::SPD
            | SupportedOntology::STATO
            | SupportedOntology::TAXRANK
            | SupportedOntology::TO
            | SupportedOntology::TRANS
            | SupportedOntology::TTO
            | SupportedOntology::VT
            | SupportedOntology::XAO
            | SupportedOntology::XLMOD
            | SupportedOntology::ZP => &[FileType::Owl, FileType::Obo],
            SupportedOntology::ADO
            | SupportedOntology::AFPO
            | SupportedOntology::AGRO
            | SupportedOntology::BCO
            | SupportedOntology::BMONT
            | SupportedOntology::CDAO
            | SupportedOntology::CHEMINF
            | SupportedOntology::CIDO
            | SupportedOntology::CLO
            | SupportedOntology::CMEO
            | SupportedOntology::COB
            | SupportedOntology::CTO
            | SupportedOntology::CVDO
            | SupportedOntology::DIDEO
            | SupportedOntology::DISDRIV
            | SupportedOntology::DUO
            | SupportedOntology::EPIO
            | SupportedOntology::FLOPO
            | SupportedOntology::FOBI
            | SupportedOntology::GECKO
            | SupportedOntology::GENEPIO
            | SupportedOntology::GEO
            | SupportedOntology::HANCESTRO
            | SupportedOntology::HOM
            | SupportedOntology::HSO
            | SupportedOntology::HTN
            | SupportedOntology::IAO
            | SupportedOntology::ICEO
            | SupportedOntology::ICO
            | SupportedOntology::IDO
            | SupportedOntology::INO
            | SupportedOntology::KISAO
            | SupportedOntology::LABO
            | SupportedOntology::MCRO
            | SupportedOntology::MF
            | SupportedOntology::MFOEM
            | SupportedOntology::MFOMD
            | SupportedOntology::MIAPA
            | SupportedOntology::MPIO
            | SupportedOntology::MRO
            | SupportedOntology::NCRO
            | SupportedOntology::NGBO
            | SupportedOntology::NOMEN
            | SupportedOntology::OAE
            | SupportedOntology::OARCS
            | SupportedOntology::OBCS
            | SupportedOntology::OBIB
            | SupportedOntology::OCCO
            | SupportedOntology::OHD
            | SupportedOntology::OHMI
            | SupportedOntology::OHPI
            | SupportedOntology::OMIT
            | SupportedOntology::ONE
            | SupportedOntology::ONS
            | SupportedOntology::ONTONEO
            | SupportedOntology::OOSTT
            | SupportedOntology::OPL
            | SupportedOntology::OPMI
            | SupportedOntology::OVAE
            | SupportedOntology::PDRO
            | SupportedOntology::PPO
            | SupportedOntology::PROCO
            | SupportedOntology::PSDO
            | SupportedOntology::SEPIO
            | SupportedOntology::TXPO
            | SupportedOntology::VO => &[FileType::Owl],
        }
    }
}

impl Display for SupportedOntology {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<SupportedOntology> for String {
    fn from(value: SupportedOntology) -> Self {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn supported_ontology_ids_are_unique_lowercase_and_listed() {
        let ids: HashSet<&str> = SupportedOntology::ALL.iter().map(|o| o.as_str()).collect();
        assert_eq!(ids.len(), SupportedOntology::ALL.len());
        for o in SupportedOntology::ALL {
            assert_eq!(o.as_str(), o.as_str().to_lowercase());
            assert_eq!(format!("{o:?}").to_lowercase(), o.as_str());
            assert!(o.file_types().contains(&FileType::Owl));
        }
    }

    #[test]
    fn ncit_has_no_json() {
        assert_eq!(
            SupportedOntology::NCIT.file_types(),
            &[FileType::Owl, FileType::Obo]
        );
        let hp: HashSet<_> = SupportedOntology::HP.file_types().iter().collect();
        assert_eq!(hp, FileType::all().iter().collect());
    }
}
