use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashMap;
use tracing::{info, debug};
use chrono::{DateTime, Utc, Datelike};

use crate::GrantArgs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrantBiasAnalysis {
    pub overall_bias_score: f64,
    pub institutional_bias: InstitutionalBias,
    pub demographic_bias: DemographicBias,
    pub geographic_bias: GeographicBias,
    pub temporal_patterns: TemporalPatterns,
    pub recommendations: Vec<BiasRecommendation>,
    pub flagged_patterns: Vec<BiasPattern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstitutionalBias {
    pub prestige_correlation: f64,
    pub concentration_index: f64,
    pub repeat_winner_rate: f64,
    pub top_institutions: Vec<InstitutionStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemographicBias {
    pub gender_disparity: f64,
    pub ethnicity_representation: HashMap<String, f64>,
    pub age_bias_score: f64,
    pub career_stage_bias: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeographicBias {
    pub regional_concentration: f64,
    pub urban_rural_disparity: f64,
    pub international_participation: f64,
    pub underrepresented_regions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalPatterns {
    pub cyclical_bias: f64,
    pub trending_favoritism: Vec<String>,
    pub review_time_bias: f64,
    pub seasonal_effects: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiasRecommendation {
    pub category: String,
    pub severity: String,
    pub description: String,
    pub action_items: Vec<String>,
    pub expected_impact: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiasPattern {
    pub pattern_type: String,
    pub severity_score: f64,
    pub description: String,
    pub evidence: Vec<String>,
    pub affected_grants: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstitutionStats {
    pub name: String,
    pub grants_received: u32,
    pub total_funding: f64,
    pub success_rate: f64,
    pub prestige_rank: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrantApplication {
    pub id: String,
    pub institution: String,
    pub principal_investigator: ApplicantProfile,
    pub amount_requested: f64,
    pub amount_awarded: f64,
    pub submission_date: DateTime<Utc>,
    pub decision_date: Option<DateTime<Utc>>,
    pub funding_agency: String,
    pub research_area: String,
    pub review_scores: Vec<f64>,
    pub awarded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicantProfile {
    pub name: String,
    pub institution: String,
    pub career_stage: String,
    pub previous_grants: u32,
    pub h_index: f64,
    pub gender: Option<String>,
    pub ethnicity: Option<String>,
    pub geographic_region: String,
}

pub struct GrantBiasDetector {
    output_dir: PathBuf,
    grant_database: Vec<GrantApplication>,
    bias_thresholds: BiasThresholds,
}

#[derive(Debug, Clone)]
pub struct BiasThresholds {
    pub institutional_concentration: f64,
    pub demographic_disparity: f64,
    pub geographic_concentration: f64,
    pub temporal_bias: f64,
}

impl Default for BiasThresholds {
    fn default() -> Self {
        Self {
            institutional_concentration: 0.3,
            demographic_disparity: 0.2,
            geographic_concentration: 0.4,
            temporal_bias: 0.25,
        }
    }
}

impl GrantBiasDetector {
    pub fn new(output_dir: PathBuf) -> Self {
        Self {
            output_dir: output_dir.join("grants"),
            grant_database: Vec::new(),
            bias_thresholds: BiasThresholds::default(),
        }
    }

    pub async fn analyze(&self, args: &GrantArgs) -> Result<()> {
        std::fs::create_dir_all(&self.output_dir)?;
        
        info!("💰 Starting Grant Bias Detection Analysis");
        info!("📁 Processing {} grant datasets", args.input.len());
        
        // Load and parse grant data
        let mut grant_applications = Vec::new();
        for input_path in &args.input {
            info!("📋 Loading grant data from: {}", input_path.display());
            let grants = self.load_grant_data(input_path).await?;
            grant_applications.extend(grants);
        }
        
        info!("📊 Analyzing {} grant applications", grant_applications.len());
        
        // Perform comprehensive bias analysis
        let bias_analysis = self.perform_bias_analysis(&grant_applications, args).await?;
        
        // Save results
        self.save_analysis(&bias_analysis).await?;
        
        // Print summary
        self.print_analysis_summary(&bias_analysis);
        
        info!("✅ Grant bias analysis complete");
        Ok(())
    }

    async fn load_grant_data(&self, path: &PathBuf) -> Result<Vec<GrantApplication>> {
        // Load grant data from various formats (CSV, JSON, etc.)
        let mut grants = Vec::new();
        
        if path.extension().and_then(|s| s.to_str()) == Some("csv") {
            grants = self.load_grants_from_csv(path).await?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
            grants = self.load_grants_from_json(path).await?;
        } else {
            // Generate sample data for demonstration
            grants = self.generate_sample_grant_data().await?;
        }
        
        debug!("Loaded {} grant applications from {}", grants.len(), path.display());
        Ok(grants)
    }

    async fn generate_sample_grant_data(&self) -> Result<Vec<GrantApplication>> {
        // Generate realistic sample grant data for demonstration
        let institutions = vec![
            "Harvard University", "MIT", "Stanford University", "UC Berkeley", 
            "Small State College", "Community Research Institute", "Regional University"
        ];
        
        let research_areas = vec![
            "Computer Science", "Biology", "Physics", "Chemistry", "Medicine", 
            "Social Sciences", "Engineering", "Mathematics"
        ];
        
        let mut grants = Vec::new();
        
        for i in 0..500 {
            let institution = institutions[i % institutions.len()].to_string();
            let is_prestigious = i % institutions.len() < 4; // First 4 are prestigious
            
            let grant = GrantApplication {
                id: format!("GRANT-{:04}", i),
                institution: institution.clone(),
                principal_investigator: ApplicantProfile {
                    name: format!("PI-{}", i),
                    institution: institution.clone(),
                    career_stage: if i % 4 == 0 { "Senior".to_string() } else { "Junior".to_string() },
                    previous_grants: if is_prestigious { 5 + (i % 10) as u32 } else { (i % 3) as u32 },
                    h_index: if is_prestigious { 25.0 + (i % 50) as f64 } else { 5.0 + (i % 15) as f64 },
                    gender: Some(if i % 3 == 0 { "Female".to_string() } else { "Male".to_string() }),
                    ethnicity: Some(if i % 5 == 0 { "Underrepresented".to_string() } else { "Other".to_string() }),
                    geographic_region: if is_prestigious { "Northeast".to_string() } else { "Other".to_string() },
                },
                amount_requested: 100000.0 + (i as f64 * 50000.0),
                amount_awarded: if is_prestigious && i % 2 == 0 { 80000.0 + (i as f64 * 40000.0) } else { 0.0 },
                submission_date: Utc::now() - chrono::Duration::days(365 - (i % 365) as i64),
                decision_date: Some(Utc::now() - chrono::Duration::days(300 - (i % 300) as i64)),
                funding_agency: "NSF".to_string(),
                research_area: research_areas[i % research_areas.len()].to_string(),
                review_scores: vec![3.5 + (i % 3) as f64, 3.8 + (i % 2) as f64],
                awarded: is_prestigious && i % 2 == 0,
            };
            
            grants.push(grant);
        }
        
        Ok(grants)
    }

    async fn load_grants_from_csv(&self, _path: &PathBuf) -> Result<Vec<GrantApplication>> {
        // TODO: Implement CSV parsing
        Ok(Vec::new())
    }

    async fn load_grants_from_json(&self, _path: &PathBuf) -> Result<Vec<GrantApplication>> {
        // TODO: Implement JSON parsing
        Ok(Vec::new())
    }

    async fn perform_bias_analysis(&self, grants: &[GrantApplication], args: &GrantArgs) -> Result<GrantBiasAnalysis> {
        info!("🔍 Analyzing institutional bias patterns");
        let institutional_bias = self.analyze_institutional_bias(grants).await?;
        
        info!("👥 Analyzing demographic bias patterns");  
        let demographic_bias = self.analyze_demographic_bias(grants).await?;
        
        info!("🌍 Analyzing geographic bias patterns");
        let geographic_bias = self.analyze_geographic_bias(grants).await?;
        
        info!("⏰ Analyzing temporal bias patterns");
        let temporal_patterns = self.analyze_temporal_patterns(grants).await?;
        
        info!("� Identifying bias patterns");
        let flagged_patterns = self.identify_bias_patterns(grants, &institutional_bias, &demographic_bias, &geographic_bias).await?;
        
        info!("💡 Generating recommendations");
        let recommendations = self.generate_recommendations(&institutional_bias, &demographic_bias, &geographic_bias, &flagged_patterns).await?;
        
        let overall_bias_score = self.calculate_overall_bias_score(&institutional_bias, &demographic_bias, &geographic_bias, &temporal_patterns);
        
        Ok(GrantBiasAnalysis {
            overall_bias_score,
            institutional_bias,
            demographic_bias,
            geographic_bias,
            temporal_patterns,
            recommendations,
            flagged_patterns,
        })
    }

    async fn analyze_institutional_bias(&self, grants: &[GrantApplication]) -> Result<InstitutionalBias> {
        let mut institution_stats: HashMap<String, (u32, f64, u32)> = HashMap::new(); // (grants_received, total_funding, applications)
        
        // Calculate institutional statistics
        for grant in grants {
            let entry = institution_stats.entry(grant.institution.clone()).or_insert((0, 0.0, 0));
            entry.2 += 1; // applications
            if grant.awarded {
                entry.0 += 1; // grants received
                entry.1 += grant.amount_awarded; // total funding
            }
        }
        
        // Calculate concentration metrics
        let total_grants = grants.iter().filter(|g| g.awarded).count();
        let total_funding: f64 = grants.iter().map(|g| g.amount_awarded).sum();
        
        // Herfindahl index for concentration
        let mut concentration_index = 0.0;
        for (_, (grants_count, _, _)) in &institution_stats {
            let share = *grants_count as f64 / total_grants as f64;
            concentration_index += share * share;
        }
        
        // Top institutions
        let mut top_institutions: Vec<_> = institution_stats.iter()
            .map(|(name, (received, funding, applied))| {
                InstitutionStats {
                    name: name.clone(),
                    grants_received: *received,
                    total_funding: *funding,
                    success_rate: if *applied > 0 { *received as f64 / *applied as f64 } else { 0.0 },
                    prestige_rank: if name.contains("Harvard") || name.contains("MIT") || name.contains("Stanford") { 1 } else { 10 },
                }
            })
            .collect();
        
        top_institutions.sort_by(|a, b| b.total_funding.partial_cmp(&a.total_funding).unwrap());
        top_institutions.truncate(10);
        
        // Calculate repeat winner rate
        let repeat_winners = institution_stats.iter().filter(|(_, (received, _, _))| *received > 3).count();
        let repeat_winner_rate = repeat_winners as f64 / institution_stats.len() as f64;
        
        // Prestige correlation
        let prestige_correlation = self.calculate_prestige_correlation(grants).await?;
        
        Ok(InstitutionalBias {
            prestige_correlation,
            concentration_index,
            repeat_winner_rate,
            top_institutions,
        })
    }

    async fn calculate_prestige_correlation(&self, grants: &[GrantApplication]) -> Result<f64> {
        // Calculate correlation between institutional prestige and funding success
        let prestigious_institutions = vec!["Harvard", "MIT", "Stanford", "UC Berkeley"];
        
        let mut prestige_scores = Vec::new();
        let mut success_scores = Vec::new();
        
        for grant in grants {
            let is_prestigious = prestigious_institutions.iter()
                .any(|&p| grant.institution.contains(p));
            prestige_scores.push(if is_prestigious { 1.0 } else { 0.0 });
            success_scores.push(if grant.awarded { 1.0 } else { 0.0 });
        }
        
        // Simple correlation calculation
        let correlation = self.calculate_correlation(&prestige_scores, &success_scores);
        Ok(correlation)
    }

    fn calculate_correlation(&self, x: &[f64], y: &[f64]) -> f64 {
        if x.len() != y.len() || x.is_empty() {
            return 0.0;
        }
        
        let n = x.len() as f64;
        let sum_x: f64 = x.iter().sum();
        let sum_y: f64 = y.iter().sum();
        let sum_xy: f64 = x.iter().zip(y.iter()).map(|(a, b)| a * b).sum();
        let sum_x2: f64 = x.iter().map(|a| a * a).sum();
        let sum_y2: f64 = y.iter().map(|b| b * b).sum();
        
        let numerator = n * sum_xy - sum_x * sum_y;
        let denominator = ((n * sum_x2 - sum_x * sum_x) * (n * sum_y2 - sum_y * sum_y)).sqrt();
        
        if denominator == 0.0 { 0.0 } else { numerator / denominator }
    }

    async fn analyze_demographic_bias(&self, grants: &[GrantApplication]) -> Result<DemographicBias> {
        let mut gender_stats: HashMap<String, (u32, u32)> = HashMap::new(); // (awarded, total)
        let mut ethnicity_stats: HashMap<String, (u32, u32)> = HashMap::new();
        let mut age_bias_indicators = Vec::new();
        let mut career_stage_stats: HashMap<String, (u32, u32)> = HashMap::new();
        
        for grant in grants {
            let pi = &grant.principal_investigator;
            
            // Gender analysis
            if let Some(gender) = &pi.gender {
                let entry = gender_stats.entry(gender.clone()).or_insert((0, 0));
                entry.1 += 1; // total applications
                if grant.awarded {
                    entry.0 += 1; // awarded
                }
            }
            
            // Ethnicity analysis
            if let Some(ethnicity) = &pi.ethnicity {
                let entry = ethnicity_stats.entry(ethnicity.clone()).or_insert((0, 0));
                entry.1 += 1;
                if grant.awarded {
                    entry.0 += 1;
                }
            }
            
            // Career stage analysis
            let entry = career_stage_stats.entry(pi.career_stage.clone()).or_insert((0, 0));
            entry.1 += 1;
            if grant.awarded {
                entry.0 += 1;
            }
            
            // Age bias indicator (using career stage as proxy)
            let age_proxy = if pi.career_stage == "Senior" { 1.0 } else { 0.0 };
            age_bias_indicators.push((age_proxy, if grant.awarded { 1.0 } else { 0.0 }));
        }
        
        // Calculate gender disparity
        let gender_disparity = self.calculate_demographic_disparity(&gender_stats);
        
        // Calculate ethnicity representation
        let mut ethnicity_representation = HashMap::new();
        for (ethnicity, (awarded, total)) in ethnicity_stats {
            let success_rate = if total > 0 { awarded as f64 / total as f64 } else { 0.0 };
            ethnicity_representation.insert(ethnicity, success_rate);
        }
        
        // Calculate age bias score
        let age_scores: Vec<f64> = age_bias_indicators.iter().map(|(age, _)| *age).collect();
        let success_scores: Vec<f64> = age_bias_indicators.iter().map(|(_, success)| *success).collect();
        let age_bias_score = self.calculate_correlation(&age_scores, &success_scores).abs();
        
        // Calculate career stage bias
        let career_stage_bias = self.calculate_demographic_disparity(&career_stage_stats);
        
        Ok(DemographicBias {
            gender_disparity,
            ethnicity_representation,
            age_bias_score,
            career_stage_bias,
        })
    }

    fn calculate_demographic_disparity(&self, stats: &HashMap<String, (u32, u32)>) -> f64 {
        let success_rates: Vec<f64> = stats.values()
            .map(|(awarded, total)| if *total > 0 { *awarded as f64 / *total as f64 } else { 0.0 })
            .collect();
        
        if success_rates.len() < 2 {
            return 0.0;
        }
        
        let mean = success_rates.iter().sum::<f64>() / success_rates.len() as f64;
        let variance = success_rates.iter()
            .map(|rate| (rate - mean).powi(2))
            .sum::<f64>() / success_rates.len() as f64;
        
        variance.sqrt() // Standard deviation as disparity measure
    }

    async fn analyze_geographic_bias(&self, grants: &[GrantApplication]) -> Result<GeographicBias> {
        let mut regional_stats: HashMap<String, (u32, u32)> = HashMap::new();
        let mut urban_rural_stats: HashMap<String, (u32, u32)> = HashMap::new();
        let mut international_count = 0;
        let mut domestic_count = 0;
        
        for grant in grants {
            let pi = &grant.principal_investigator;
            
            // Regional analysis
            let entry = regional_stats.entry(pi.geographic_region.clone()).or_insert((0, 0));
            entry.1 += 1;
            if grant.awarded {
                entry.0 += 1;
            }
            
            // International vs domestic (simplified)
            if pi.geographic_region.contains("International") {
                international_count += 1;
            } else {
                domestic_count += 1;
            }
            
            // Urban vs rural classification (simplified)
            let is_urban = pi.institution.contains("University") || pi.institution.contains("Institute");
            let urban_rural_key = if is_urban { "Urban" } else { "Rural" };
            let entry = urban_rural_stats.entry(urban_rural_key.to_string()).or_insert((0, 0));
            entry.1 += 1;
            if grant.awarded {
                entry.0 += 1;
            }
        }
        
        // Calculate regional concentration using Herfindahl index
        let total_awards: u32 = regional_stats.values().map(|(awarded, _)| awarded).sum();
        let mut regional_concentration = 0.0;
        for (_, (awarded, _)) in &regional_stats {
            if total_awards > 0 {
                let share = *awarded as f64 / total_awards as f64;
                regional_concentration += share * share;
            }
        }
        
        // Calculate urban-rural disparity
        let urban_rural_disparity = self.calculate_demographic_disparity(&urban_rural_stats);
        
        // International participation rate
        let total_participants = international_count + domestic_count;
        let international_participation = if total_participants > 0 {
            international_count as f64 / total_participants as f64
        } else {
            0.0
        };
        
        // Identify underrepresented regions
        let underrepresented_regions = regional_stats.iter()
            .filter(|(_, (awarded, total))| {
                if *total > 10 { // Only consider regions with sufficient applications
                    let success_rate = *awarded as f64 / *total as f64;
                    success_rate < 0.1 // Less than 10% success rate
                } else {
                    false
                }
            })
            .map(|(region, _)| region.clone())
            .collect();
        
        Ok(GeographicBias {
            regional_concentration,
            urban_rural_disparity,
            international_participation,
            underrepresented_regions,
        })
    }

    async fn analyze_temporal_patterns(&self, grants: &[GrantApplication]) -> Result<TemporalPatterns> {
        let mut monthly_stats: HashMap<u32, (u32, u32)> = HashMap::new(); // month -> (awarded, total)
        let mut review_times = Vec::new();
        let mut trending_institutions = HashMap::new();
        
        for grant in grants {
            let month = grant.submission_date.month();
            let entry = monthly_stats.entry(month).or_insert((0, 0));
            entry.1 += 1;
            if grant.awarded {
                entry.0 += 1;
            }
            
            // Review time analysis
            if let Some(decision_date) = grant.decision_date {
                let review_days = (decision_date - grant.submission_date).num_days();
                review_times.push((review_days as f64, if grant.awarded { 1.0 } else { 0.0 }));
            }
            
            // Track trending institutions
            *trending_institutions.entry(grant.institution.clone()).or_insert(0) += 1;
        }
        
        // Calculate cyclical bias (variance in monthly success rates)
        let monthly_success_rates: Vec<f64> = monthly_stats.values()
            .map(|(awarded, total)| if *total > 0 { *awarded as f64 / *total as f64 } else { 0.0 })
            .collect();
        
        let cyclical_bias = if monthly_success_rates.len() > 1 {
            let mean = monthly_success_rates.iter().sum::<f64>() / monthly_success_rates.len() as f64;
            let variance = monthly_success_rates.iter()
                .map(|rate| (rate - mean).powi(2))
                .sum::<f64>() / monthly_success_rates.len() as f64;
            variance.sqrt()
        } else {
            0.0
        };
        
        // Review time bias
        let review_time_scores: Vec<f64> = review_times.iter().map(|(time, _)| *time).collect();
        let success_scores: Vec<f64> = review_times.iter().map(|(_, success)| *success).collect();
        let review_time_bias = if !review_time_scores.is_empty() {
            self.calculate_correlation(&review_time_scores, &success_scores).abs()
        } else {
            0.0
        };
        
        // Trending favoritism
        let mut trending_favoritism: Vec<_> = trending_institutions.iter()
            .filter(|(_, count)| **count > 10)
            .map(|(institution, _)| institution.clone())
            .collect();
        trending_favoritism.sort();
        trending_favoritism.truncate(5);
        
        // Seasonal effects
        let mut seasonal_effects = HashMap::new();
        for (month, (awarded, total)) in monthly_stats {
            let success_rate = if total > 0 { awarded as f64 / total as f64 } else { 0.0 };
            let season = match month {
                12 | 1 | 2 => "Winter",
                3 | 4 | 5 => "Spring", 
                6 | 7 | 8 => "Summer",
                9 | 10 | 11 => "Fall",
                _ => "Unknown",
            };
            seasonal_effects.insert(season.to_string(), success_rate);
        }
        
        Ok(TemporalPatterns {
            cyclical_bias,
            trending_favoritism,
            review_time_bias,
            seasonal_effects,
        })
    }

    async fn identify_bias_patterns(&self, grants: &[GrantApplication], institutional: &InstitutionalBias, demographic: &DemographicBias, geographic: &GeographicBias) -> Result<Vec<BiasPattern>> {
        let mut patterns = Vec::new();
        
        // High institutional concentration
        if institutional.concentration_index > self.bias_thresholds.institutional_concentration {
            patterns.push(BiasPattern {
                pattern_type: "Institutional Concentration".to_string(),
                severity_score: institutional.concentration_index,
                description: "Grants are heavily concentrated among a small number of prestigious institutions".to_string(),
                evidence: vec![
                    format!("Concentration index: {:.3}", institutional.concentration_index),
                    format!("Top 3 institutions receive {:.1}% of funding", 
                           institutional.top_institutions.iter().take(3).map(|i| i.total_funding).sum::<f64>() / 
                           institutional.top_institutions.iter().map(|i| i.total_funding).sum::<f64>() * 100.0),
                ],
                affected_grants: institutional.top_institutions.iter().take(3).map(|i| i.grants_received).sum(),
            });
        }
        
        // High prestige correlation
        if institutional.prestige_correlation > 0.5 {
            patterns.push(BiasPattern {
                pattern_type: "Prestige Bias".to_string(),
                severity_score: institutional.prestige_correlation,
                description: "Strong correlation between institutional prestige and funding success".to_string(),
                evidence: vec![
                    format!("Prestige correlation: {:.3}", institutional.prestige_correlation),
                ],
                affected_grants: grants.len() as u32,
            });
        }
        
        // Gender disparity
        if demographic.gender_disparity > self.bias_thresholds.demographic_disparity {
            patterns.push(BiasPattern {
                pattern_type: "Gender Disparity".to_string(),
                severity_score: demographic.gender_disparity,
                description: "Significant disparity in funding success rates between genders".to_string(),
                evidence: vec![
                    format!("Gender disparity score: {:.3}", demographic.gender_disparity),
                ],
                affected_grants: grants.len() as u32 / 2, // Rough estimate
            });
        }
        
        // Geographic concentration
        if geographic.regional_concentration > self.bias_thresholds.geographic_concentration {
            patterns.push(BiasPattern {
                pattern_type: "Geographic Concentration".to_string(),
                severity_score: geographic.regional_concentration,
                description: "Funding is geographically concentrated in specific regions".to_string(),
                evidence: vec![
                    format!("Regional concentration index: {:.3}", geographic.regional_concentration),
                    format!("Underrepresented regions: {}", geographic.underrepresented_regions.len()),
                ],
                affected_grants: grants.len() as u32,
            });
        }
        
        Ok(patterns)
    }

    async fn generate_recommendations(&self, institutional: &InstitutionalBias, demographic: &DemographicBias, geographic: &GeographicBias, patterns: &[BiasPattern]) -> Result<Vec<BiasRecommendation>> {
        let mut recommendations = Vec::new();
        
        // Institutional bias recommendations
        if institutional.concentration_index > 0.3 {
            recommendations.push(BiasRecommendation {
                category: "Institutional Diversity".to_string(),
                severity: "High".to_string(),
                description: "Implement measures to diversify institutional representation in grant awards".to_string(),
                action_items: vec![
                    "Set targets for funding distribution across institution types".to_string(),
                    "Implement blind review processes".to_string(),
                    "Create specific tracks for emerging institutions".to_string(),
                    "Provide capacity building support for underrepresented institutions".to_string(),
                ],
                expected_impact: 0.7,
            });
        }
        
        // Demographic bias recommendations
        if demographic.gender_disparity > 0.2 {
            recommendations.push(BiasRecommendation {
                category: "Demographic Equity".to_string(),
                severity: "Medium".to_string(),
                description: "Address demographic disparities in funding allocation".to_string(),
                action_items: vec![
                    "Implement diverse review panels".to_string(),
                    "Provide unconscious bias training for reviewers".to_string(),
                    "Monitor demographic metrics in real-time".to_string(),
                    "Create mentorship programs for underrepresented groups".to_string(),
                ],
                expected_impact: 0.6,
            });
        }
        
        // Geographic bias recommendations
        if geographic.regional_concentration > 0.4 {
            recommendations.push(BiasRecommendation {
                category: "Geographic Equity".to_string(),
                severity: "Medium".to_string(),
                description: "Improve geographic distribution of research funding".to_string(),
                action_items: vec![
                    "Establish regional funding quotas".to_string(),
                    "Support EPSCoR and similar programs".to_string(),
                    "Encourage multi-institutional collaborations".to_string(),
                    "Invest in research infrastructure in underserved regions".to_string(),
                ],
                expected_impact: 0.5,
            });
        }
        
        // Pattern-specific recommendations
        for pattern in patterns {
            if pattern.severity_score > 0.7 {
                recommendations.push(BiasRecommendation {
                    category: format!("Critical: {}", pattern.pattern_type),
                    severity: "Critical".to_string(),
                    description: format!("Immediate action required to address {}", pattern.description),
                    action_items: vec![
                        "Conduct detailed investigation".to_string(),
                        "Implement corrective measures".to_string(),
                        "Monitor progress monthly".to_string(),
                    ],
                    expected_impact: 0.8,
                });
            }
        }
        
        Ok(recommendations)
    }

    fn calculate_overall_bias_score(&self, institutional: &InstitutionalBias, demographic: &DemographicBias, geographic: &GeographicBias, temporal: &TemporalPatterns) -> f64 {
        let weights = [0.3, 0.25, 0.25, 0.2]; // institutional, demographic, geographic, temporal
        let scores = [
            (institutional.prestige_correlation + institutional.concentration_index) / 2.0,
            (demographic.gender_disparity + demographic.age_bias_score + demographic.career_stage_bias) / 3.0,
            (geographic.regional_concentration + geographic.urban_rural_disparity) / 2.0,
            (temporal.cyclical_bias + temporal.review_time_bias) / 2.0,
        ];
        
        scores.iter().zip(weights.iter()).map(|(score, weight)| score * weight).sum()
    }

    async fn save_analysis(&self, analysis: &GrantBiasAnalysis) -> Result<()> {
        // Save detailed JSON report
        let json_path = self.output_dir.join("grant_bias_analysis.json");
        let json = serde_json::to_string_pretty(analysis)?;
        std::fs::write(json_path, json)?;
        
        // Save human-readable summary
        let summary_path = self.output_dir.join("grant_bias_summary.txt");
        let summary = self.generate_text_summary(analysis);
        std::fs::write(summary_path, summary)?;
        
        // Save recommendations as separate file
        let rec_path = self.output_dir.join("bias_recommendations.txt");
        let recommendations = self.generate_recommendations_report(&analysis.recommendations);
        std::fs::write(rec_path, recommendations)?;
        
        Ok(())
    }

    fn generate_text_summary(&self, analysis: &GrantBiasAnalysis) -> String {
        let mut summary = String::new();
        summary.push_str("💰 GRANT BIAS DETECTION REPORT\n");
        summary.push_str("═══════════════════════════════\n\n");
        
        summary.push_str(&format!("🎯 Overall Bias Score: {:.3}/1.0\n", analysis.overall_bias_score));
        summary.push_str(&format!("🚨 Critical Patterns Detected: {}\n", 
                                analysis.flagged_patterns.iter().filter(|p| p.severity_score > 0.7).count()));
        summary.push_str(&format!("💡 Recommendations Generated: {}\n\n", analysis.recommendations.len()));
        
        summary.push_str("🏛️ INSTITUTIONAL BIAS ANALYSIS:\n");
        summary.push_str(&format!("  • Prestige Correlation: {:.3}\n", analysis.institutional_bias.prestige_correlation));
        summary.push_str(&format!("  • Concentration Index: {:.3}\n", analysis.institutional_bias.concentration_index));
        summary.push_str(&format!("  • Repeat Winner Rate: {:.1}%\n", analysis.institutional_bias.repeat_winner_rate * 100.0));
        
        summary.push_str("\n👥 DEMOGRAPHIC BIAS ANALYSIS:\n");
        summary.push_str(&format!("  • Gender Disparity: {:.3}\n", analysis.demographic_bias.gender_disparity));
        summary.push_str(&format!("  • Age Bias Score: {:.3}\n", analysis.demographic_bias.age_bias_score));
        summary.push_str(&format!("  • Career Stage Bias: {:.3}\n", analysis.demographic_bias.career_stage_bias));
        
        summary.push_str("\n🌍 GEOGRAPHIC BIAS ANALYSIS:\n");
        summary.push_str(&format!("  • Regional Concentration: {:.3}\n", analysis.geographic_bias.regional_concentration));
        summary.push_str(&format!("  • Urban-Rural Disparity: {:.3}\n", analysis.geographic_bias.urban_rural_disparity));
        summary.push_str(&format!("  • International Participation: {:.1}%\n", analysis.geographic_bias.international_participation * 100.0));
        
        summary.push_str("\n⏰ TEMPORAL PATTERNS:\n");
        summary.push_str(&format!("  • Cyclical Bias: {:.3}\n", analysis.temporal_patterns.cyclical_bias));
        summary.push_str(&format!("  • Review Time Bias: {:.3}\n", analysis.temporal_patterns.review_time_bias));
        
        summary.push_str("\n🚨 CRITICAL PATTERNS:\n");
        for pattern in &analysis.flagged_patterns {
            if pattern.severity_score > 0.5 {
                summary.push_str(&format!("  • {}: {:.3} severity\n", pattern.pattern_type, pattern.severity_score));
                summary.push_str(&format!("    {}\n", pattern.description));
            }
        }
        
        summary
    }

    fn generate_recommendations_report(&self, recommendations: &[BiasRecommendation]) -> String {
        let mut report = String::new();
        report.push_str("💡 GRANT BIAS MITIGATION RECOMMENDATIONS\n");
        report.push_str("════════════════════════════════════════\n\n");
        
        for (i, rec) in recommendations.iter().enumerate() {
            report.push_str(&format!("{}. {} [{}]\n", i + 1, rec.category, rec.severity));
            report.push_str(&format!("   {}\n\n", rec.description));
            report.push_str("   Action Items:\n");
            for action in &rec.action_items {
                report.push_str(&format!("   • {}\n", action));
            }
            report.push_str(&format!("   Expected Impact: {:.1}%\n\n", rec.expected_impact * 100.0));
        }
        
        report
    }

    fn print_analysis_summary(&self, analysis: &GrantBiasAnalysis) {
        println!("\n💰 GRANT BIAS DETECTION SUMMARY");
        println!("═══════════════════════════════════");
        println!("🎯 Overall bias score: {:.3}/1.0", analysis.overall_bias_score);
        println!("🏛️ Institutional concentration: {:.3}", analysis.institutional_bias.concentration_index);
        println!("👥 Demographic disparity: {:.3}", analysis.demographic_bias.gender_disparity);
        println!("🌍 Geographic concentration: {:.3}", analysis.geographic_bias.regional_concentration);
        
        let critical_patterns = analysis.flagged_patterns.iter().filter(|p| p.severity_score > 0.7).count();
        println!("🚨 Critical bias patterns: {}", critical_patterns);
        println!("💡 Recommendations generated: {}", analysis.recommendations.len());
        
        if analysis.overall_bias_score > 0.5 {
            println!("⚠️  HIGH BIAS DETECTED - Immediate action recommended");
        } else if analysis.overall_bias_score > 0.3 {
            println!("⚠️  MODERATE BIAS - Monitoring and intervention suggested");
        } else {
            println!("✅ ACCEPTABLE BIAS LEVELS - Continue monitoring");
        }
    }
}
