use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::{info, warn, debug};

use crate::{IntegrityScore, AnalysisResult, MeritArgs};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeritScore {
    pub overall_merit: f64,
    pub originality_score: f64,
    pub reproducibility_score: f64,
    pub systemic_impact_score: f64,
    pub methodological_rigor: f64,
    pub transparency_score: f64,
    pub bias_adjusted_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OriginalityAnalysis {
    pub novelty_score: f64,
    pub conceptual_originality: f64,
    pub methodological_originality: f64,
    pub similarity_to_existing: Vec<SimilarityMatch>,
    pub plagiarism_indicators: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproducibilityAssessment {
    pub methodology_clarity: f64,
    pub data_availability: f64,
    pub code_availability: f64,
    pub computational_reproducibility: f64,
    pub replication_attempts: u32,
    pub replication_success_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemicImpactAnalysis {
    pub citation_impact: f64,
    pub cross_disciplinary_influence: f64,
    pub policy_influence: f64,
    pub industry_adoption: f64,
    pub societal_benefit: f64,
    pub long_term_significance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrestigeBiasAnalysis {
    pub institutional_bias_score: f64,
    pub author_reputation_bias: f64,
    pub publication_venue_bias: f64,
    pub geographic_bias: f64,
    pub adjusted_merit: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityMatch {
    pub title: String,
    pub authors: Vec<String>,
    pub similarity_score: f64,
    pub overlap_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationPath {
    pub current_score: f64,
    pub potential_score: f64,
    pub improvement_areas: Vec<ImprovementArea>,
    pub actionable_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImprovementArea {
    pub area: String,
    pub current_score: f64,
    pub target_score: f64,
    pub impact_weight: f64,
    pub recommendations: Vec<String>,
}

pub struct MeritEngine {
    output_dir: PathBuf,
    originality_database: OriginalityDatabase,
    reproducibility_tracker: ReproducibilityTracker,
    impact_analyzer: ImpactAnalyzer,
    bias_detector: BiasDetector,
}

impl MeritEngine {
    pub fn new(output_dir: PathBuf) -> Self {
        Self {
            output_dir: output_dir.join("merit"),
            originality_database: OriginalityDatabase::new(),
            reproducibility_tracker: ReproducibilityTracker::new(),
            impact_analyzer: ImpactAnalyzer::new(),
            bias_detector: BiasDetector::new(),
        }
    }

    pub async fn score(&self, args: &MeritArgs) -> Result<()> {
        std::fs::create_dir_all(&self.output_dir)?;
        
        info!("⚖️ Starting Transparent Merit Engine");
        info!("📁 Processing {} research outputs", args.input.len());
        
        let mut results = Vec::new();
        
        for output_path in &args.input {
            info!("🔬 Scoring research output: {}", output_path.display());
            
            // Extract research content and metadata
            let research_output = self.extract_research_output(output_path).await?;
            
            // Analyze originality if requested
            let originality_analysis = if args.originality {
                Some(self.analyze_originality(&research_output).await?)
            } else {
                None
            };
            
            // Assess reproducibility if requested
            let reproducibility_assessment = if args.reproducibility {
                Some(self.assess_reproducibility(&research_output).await?)
            } else {
                None
            };
            
            // Calculate systemic impact if requested
            let impact_analysis = if args.impact {
                Some(self.analyze_systemic_impact(&research_output).await?)
            } else {
                None
            };
            
            // Strip prestige bias if requested
            let bias_analysis = if args.strip_bias {
                Some(self.analyze_prestige_bias(&research_output).await?)
            } else {
                None
            };
            
            // Calculate comprehensive merit score
            let merit_score = self.calculate_merit_score(
                &research_output,
                &originality_analysis,
                &reproducibility_assessment,
                &impact_analysis,
                &bias_analysis,
            ).await?;
            
            // Generate optimization path
            let optimization_path = self.generate_optimization_path(&merit_score).await?;
            
            // Convert to standard result format
            let integrity_score = self.merit_to_integrity_score(&merit_score).await?;
            
            let result = AnalysisResult {
                id: self.generate_output_id(output_path),
                title: research_output.title.clone(),
                authors: research_output.authors.clone(),
                integrity_score,
                anomalies: self.identify_merit_anomalies(&merit_score, &bias_analysis),
                recommendations: optimization_path.actionable_steps.clone(),
                symbolic_patterns: self.extract_merit_patterns(&merit_score).await?,
            };
            
            results.push(result);
            
            // Save detailed merit report
            self.save_detailed_merit_report(
                output_path,
                &merit_score,
                &originality_analysis,
                &reproducibility_assessment,
                &impact_analysis,
                &bias_analysis,
                &optimization_path,
            ).await?;
        }
        
        // Save consolidated results
        self.save_results(&results).await?;
        
        info!("✅ Merit scoring complete");
        self.print_summary(&results);
        
        Ok(())
    }

    pub async fn analyze_corpus(&self, corpus_dir: &PathBuf) -> Result<()> {
        info!("📚 Analyzing research corpus for merit patterns");
        
        // Find all research outputs in corpus
        let outputs = self.find_research_outputs(corpus_dir).await?;
        info!("📄 Found {} research outputs to analyze", outputs.len());
        
        // Perform batch analysis
        for output in outputs {
            debug!("Analyzing research output: {}", output.display());
            // Stub implementation - would analyze each output
        }
        
        Ok(())
    }

    async fn extract_research_output(&self, path: &PathBuf) -> Result<ResearchOutput> {
        // Stub implementation - would extract real content from research papers
        Ok(ResearchOutput {
            title: format!("Research from {}", path.file_name().unwrap().to_string_lossy()),
            authors: vec!["Dr. Smith".to_string(), "Prof. Johnson".to_string()],
            abstract_text: "This paper presents novel findings in the field...".to_string(),
            content: "Full paper content would be here...".to_string(),
            methodology: "We employed a rigorous experimental design...".to_string(),
            results: "Our results demonstrate significant improvements...".to_string(),
            references: vec!["Reference 1".to_string(), "Reference 2".to_string()],
            keywords: vec!["machine learning".to_string(), "optimization".to_string()],
            publication_year: 2023,
            venue: "Top-tier Conference".to_string(),
            doi: Some("10.1000/example".to_string()),
            institutional_affiliations: vec!["University A".to_string(), "Research Institute B".to_string()],
        })
    }

    async fn analyze_originality(&self, output: &ResearchOutput) -> Result<OriginalityAnalysis> {
        info!("🔍 Analyzing originality for: {}", output.title);
        
        // Check for conceptual novelty
        let conceptual_originality = self.assess_conceptual_novelty(output).await?;
        
        // Check for methodological novelty
        let methodological_originality = self.assess_methodological_novelty(output).await?;
        
        // Find similar existing work
        let similarity_matches = self.find_similar_work(output).await?;
        
        // Detect potential plagiarism
        let plagiarism_indicators = self.detect_plagiarism(output).await?;
        
        // Calculate overall novelty score
        let novelty_score = (conceptual_originality + methodological_originality) / 2.0
            - similarity_matches.iter().map(|s| s.similarity_score).max_by(|a, b| a.partial_cmp(b).unwrap()).unwrap_or(0.0);
        
        Ok(OriginalityAnalysis {
            novelty_score: novelty_score.max(0.0),
            conceptual_originality,
            methodological_originality,
            similarity_to_existing: similarity_matches,
            plagiarism_indicators,
        })
    }

    async fn assess_reproducibility(&self, output: &ResearchOutput) -> Result<ReproducibilityAssessment> {
        info!("🔬 Assessing reproducibility for: {}", output.title);
        
        // Analyze methodology clarity
        let methodology_clarity = self.analyze_methodology_clarity(output).await?;
        
        // Check data availability
        let data_availability = self.check_data_availability(output).await?;
        
        // Check code availability
        let code_availability = self.check_code_availability(output).await?;
        
        // Assess computational reproducibility
        let computational_reproducibility = self.assess_computational_reproducibility(output).await?;
        
        // Get replication statistics
        let (replication_attempts, success_rate) = self.get_replication_stats(output).await?;
        
        Ok(ReproducibilityAssessment {
            methodology_clarity,
            data_availability,
            code_availability,
            computational_reproducibility,
            replication_attempts,
            replication_success_rate: success_rate,
        })
    }

    async fn analyze_systemic_impact(&self, output: &ResearchOutput) -> Result<SystemicImpactAnalysis> {
        info!("📈 Analyzing systemic impact for: {}", output.title);
        
        // Analyze citation impact (corrected for time)
        let citation_impact = self.analyze_citation_impact(output).await?;
        
        // Measure cross-disciplinary influence
        let cross_disciplinary_influence = self.measure_cross_disciplinary_influence(output).await?;
        
        // Assess policy influence
        let policy_influence = self.assess_policy_influence(output).await?;
        
        // Measure industry adoption
        let industry_adoption = self.measure_industry_adoption(output).await?;
        
        // Calculate societal benefit
        let societal_benefit = self.calculate_societal_benefit(output).await?;
        
        // Predict long-term significance
        let long_term_significance = self.predict_long_term_significance(output).await?;
        
        Ok(SystemicImpactAnalysis {
            citation_impact,
            cross_disciplinary_influence,
            policy_influence,
            industry_adoption,
            societal_benefit,
            long_term_significance,
        })
    }

    async fn analyze_prestige_bias(&self, output: &ResearchOutput) -> Result<PrestigeBiasAnalysis> {
        info!("🎭 Analyzing prestige bias for: {}", output.title);
        
        // Detect institutional bias
        let institutional_bias = self.detect_institutional_bias(output).await?;
        
        // Detect author reputation bias
        let author_reputation_bias = self.detect_author_reputation_bias(output).await?;
        
        // Detect publication venue bias
        let venue_bias = self.detect_venue_bias(output).await?;
        
        // Detect geographic bias
        let geographic_bias = self.detect_geographic_bias(output).await?;
        
        // Calculate bias-adjusted merit
        let total_bias = (institutional_bias + author_reputation_bias + venue_bias + geographic_bias) / 4.0;
        let adjusted_merit = 1.0 - total_bias; // Simple adjustment, could be more sophisticated
        
        Ok(PrestigeBiasAnalysis {
            institutional_bias_score: institutional_bias,
            author_reputation_bias,
            publication_venue_bias: venue_bias,
            geographic_bias,
            adjusted_merit,
        })
    }

    async fn calculate_merit_score(
        &self,
        output: &ResearchOutput,
        originality: &Option<OriginalityAnalysis>,
        reproducibility: &Option<ReproducibilityAssessment>,
        impact: &Option<SystemicImpactAnalysis>,
        bias: &Option<PrestigeBiasAnalysis>,
    ) -> Result<MeritScore> {
        // Calculate component scores with weights
        let originality_score = originality.as_ref().map(|o| o.novelty_score).unwrap_or(0.5);
        let reproducibility_score = reproducibility.as_ref().map(|r| {
            (r.methodology_clarity + r.data_availability + r.code_availability + r.computational_reproducibility) / 4.0
        }).unwrap_or(0.5);
        let impact_score = impact.as_ref().map(|i| {
            (i.citation_impact + i.cross_disciplinary_influence + i.societal_benefit + i.long_term_significance) / 4.0
        }).unwrap_or(0.5);
        
        // Base methodological rigor assessment
        let methodological_rigor = self.assess_methodological_rigor(output).await?;
        
        // Base transparency assessment
        let transparency_score = self.assess_transparency(output).await?;
        
        // Apply bias adjustment
        let bias_adjustment = bias.as_ref().map(|b| b.adjusted_merit).unwrap_or(1.0);
        
        // Calculate weighted overall merit (bias-adjusted)
        let weights = MeritWeights::default();
        let raw_overall = (
            originality_score * weights.originality +
            reproducibility_score * weights.reproducibility +
            impact_score * weights.impact +
            methodological_rigor * weights.rigor +
            transparency_score * weights.transparency
        ) / weights.total();
        
        let overall_merit = raw_overall * bias_adjustment;
        
        Ok(MeritScore {
            overall_merit,
            originality_score,
            reproducibility_score,
            systemic_impact_score: impact_score,
            methodological_rigor,
            transparency_score,
            bias_adjusted_score: bias_adjustment,
        })
    }

    async fn generate_optimization_path(&self, merit_score: &MeritScore) -> Result<OptimizationPath> {
        let mut improvement_areas = Vec::new();
        let mut actionable_steps = Vec::new();
        
        // Identify areas for improvement
        if merit_score.originality_score < 0.7 {
            improvement_areas.push(ImprovementArea {
                area: "Originality".to_string(),
                current_score: merit_score.originality_score,
                target_score: 0.8,
                impact_weight: 0.25,
                recommendations: vec![
                    "Conduct more comprehensive literature review".to_string(),
                    "Develop novel methodological approaches".to_string(),
                    "Explore unconventional problem formulations".to_string(),
                ],
            });
            actionable_steps.push("Enhance novelty through deeper theoretical foundations".to_string());
        }
        
        if merit_score.reproducibility_score < 0.7 {
            improvement_areas.push(ImprovementArea {
                area: "Reproducibility".to_string(),
                current_score: merit_score.reproducibility_score,
                target_score: 0.85,
                impact_weight: 0.3,
                recommendations: vec![
                    "Provide detailed methodology descriptions".to_string(),
                    "Make data and code publicly available".to_string(),
                    "Include computational environment specifications".to_string(),
                ],
            });
            actionable_steps.push("Improve reproducibility through open science practices".to_string());
        }
        
        if merit_score.systemic_impact_score < 0.6 {
            improvement_areas.push(ImprovementArea {
                area: "Systemic Impact".to_string(),
                current_score: merit_score.systemic_impact_score,
                target_score: 0.75,
                impact_weight: 0.2,
                recommendations: vec![
                    "Consider broader societal implications".to_string(),
                    "Engage with policy makers and industry".to_string(),
                    "Develop cross-disciplinary collaborations".to_string(),
                ],
            });
            actionable_steps.push("Expand impact through strategic collaborations".to_string());
        }
        
        // Calculate potential score after improvements
        let potential_score = self.calculate_potential_score(merit_score, &improvement_areas).await?;
        
        Ok(OptimizationPath {
            current_score: merit_score.overall_merit,
            potential_score,
            improvement_areas,
            actionable_steps,
        })
    }

    // Helper methods for assessments
    async fn assess_conceptual_novelty(&self, output: &ResearchOutput) -> Result<f64> {
        // Analyze conceptual contributions using NLP and semantic analysis
        Ok(0.75) // Stub implementation
    }

    async fn assess_methodological_novelty(&self, output: &ResearchOutput) -> Result<f64> {
        // Analyze methodological innovations
        Ok(0.68) // Stub implementation  
    }

    async fn find_similar_work(&self, output: &ResearchOutput) -> Result<Vec<SimilarityMatch>> {
        // Search for similar existing work using semantic similarity
        Ok(vec![
            SimilarityMatch {
                title: "Similar Work 1".to_string(),
                authors: vec!["Author A".to_string()],
                similarity_score: 0.3,
                overlap_type: "Methodological".to_string(),
            }
        ])
    }

    async fn detect_plagiarism(&self, _output: &ResearchOutput) -> Result<Vec<String>> {
        // Detect potential plagiarism indicators
        Ok(Vec::new()) // Clean result
    }

    async fn analyze_methodology_clarity(&self, output: &ResearchOutput) -> Result<f64> {
        // Analyze clarity and completeness of methodology description
        let word_count = output.methodology.split_whitespace().count();
        Ok((word_count as f64 / 500.0).min(1.0)) // Simple heuristic
    }

    async fn check_data_availability(&self, _output: &ResearchOutput) -> Result<f64> {
        // Check if data is publicly available
        Ok(0.6) // Stub implementation
    }

    async fn check_code_availability(&self, _output: &ResearchOutput) -> Result<f64> {
        // Check if code is publicly available
        Ok(0.4) // Stub implementation
    }

    async fn assess_computational_reproducibility(&self, _output: &ResearchOutput) -> Result<f64> {
        // Assess computational reproducibility
        Ok(0.7) // Stub implementation
    }

    async fn get_replication_stats(&self, _output: &ResearchOutput) -> Result<(u32, f64)> {
        // Get replication attempt statistics
        Ok((3, 0.67)) // 3 attempts, 67% success rate
    }

    async fn analyze_citation_impact(&self, output: &ResearchOutput) -> Result<f64> {
        // Analyze citation impact adjusted for publication age
        let years_since_pub = 2024 - output.publication_year;
        let age_factor = (years_since_pub as f64).sqrt();
        Ok((0.5 * age_factor).min(1.0)) // Stub implementation
    }

    async fn measure_cross_disciplinary_influence(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.6) // Stub implementation
    }

    async fn assess_policy_influence(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.3) // Stub implementation
    }

    async fn measure_industry_adoption(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.4) // Stub implementation
    }

    async fn calculate_societal_benefit(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.65) // Stub implementation
    }

    async fn predict_long_term_significance(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.55) // Stub implementation
    }

    async fn detect_institutional_bias(&self, output: &ResearchOutput) -> Result<f64> {
        // Detect bias based on institutional prestige
        let has_prestigious_affiliation = output.institutional_affiliations.iter()
            .any(|a| a.contains("Harvard") || a.contains("MIT") || a.contains("Stanford"));
        Ok(if has_prestigious_affiliation { 0.2 } else { 0.0 })
    }

    async fn detect_author_reputation_bias(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.1) // Stub implementation
    }

    async fn detect_venue_bias(&self, output: &ResearchOutput) -> Result<f64> {
        // Detect bias based on publication venue prestige
        let is_top_venue = output.venue.contains("Nature") || output.venue.contains("Science") || output.venue.contains("NIPS");
        Ok(if is_top_venue { 0.15 } else { 0.05 })
    }

    async fn detect_geographic_bias(&self, _output: &ResearchOutput) -> Result<f64> {
        Ok(0.05) // Stub implementation
    }

    async fn assess_methodological_rigor(&self, output: &ResearchOutput) -> Result<f64> {
        // Assess rigor of experimental design and analysis
        let has_controls = output.methodology.contains("control");
        let has_statistics = output.results.contains("significant");
        Ok(if has_controls && has_statistics { 0.8 } else { 0.6 })
    }

    async fn assess_transparency(&self, output: &ResearchOutput) -> Result<f64> {
        // Assess transparency of reporting
        let has_limitations = output.content.contains("limitation");
        let has_doi = output.doi.is_some();
        Ok(if has_limitations && has_doi { 0.9 } else { 0.7 })
    }

    async fn calculate_potential_score(&self, current: &MeritScore, improvements: &[ImprovementArea]) -> Result<f64> {
        let mut potential = current.overall_merit;
        
        for area in improvements {
            let improvement = (area.target_score - area.current_score) * area.impact_weight;
            potential += improvement;
        }
        
        Ok(potential.min(1.0))
    }

    // Utility methods
    async fn merit_to_integrity_score(&self, merit: &MeritScore) -> Result<IntegrityScore> {
        Ok(IntegrityScore {
            overall: merit.overall_merit,
            authorship: 0.0, // Not calculated in merit module
            dataset_quality: 0.0, // Not calculated in merit module
            merit: merit.overall_merit,
            transparency: merit.transparency_score,
            timestamp: chrono::Utc::now(),
        })
    }

    fn identify_merit_anomalies(&self, merit: &MeritScore, bias: &Option<PrestigeBiasAnalysis>) -> Vec<String> {
        let mut anomalies = Vec::new();
        
        if merit.originality_score < 0.3 {
            anomalies.push("Low originality score - potential incremental work".to_string());
        }
        
        if merit.reproducibility_score < 0.4 {
            anomalies.push("Poor reproducibility - methodology unclear or data unavailable".to_string());
        }
        
        if let Some(bias_analysis) = bias {
            if bias_analysis.institutional_bias_score > 0.3 {
                anomalies.push("High institutional prestige bias detected".to_string());
            }
            if bias_analysis.publication_venue_bias > 0.2 {
                anomalies.push("Publication venue bias detected".to_string());
            }
        }
        
        anomalies
    }

    async fn extract_merit_patterns(&self, merit: &MeritScore) -> Result<HashMap<String, f64>> {
        let mut patterns = HashMap::new();
        
        patterns.insert("overall_merit".to_string(), merit.overall_merit);
        patterns.insert("originality".to_string(), merit.originality_score);
        patterns.insert("reproducibility".to_string(), merit.reproducibility_score);
        patterns.insert("impact".to_string(), merit.systemic_impact_score);
        patterns.insert("rigor".to_string(), merit.methodological_rigor);
        patterns.insert("transparency".to_string(), merit.transparency_score);
        patterns.insert("bias_adjustment".to_string(), merit.bias_adjusted_score);
        
        Ok(patterns)
    }

    fn generate_output_id(&self, path: &PathBuf) -> String {
        format!("output_{}", path.file_stem().unwrap().to_string_lossy())
    }

    async fn find_research_outputs(&self, dir: &PathBuf) -> Result<Vec<PathBuf>> {
        let mut outputs = Vec::new();
        
        if dir.is_dir() {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if ext == "pdf" || ext == "txt" || ext == "md" {
                            outputs.push(path);
                        }
                    }
                }
            }
        }
        
        Ok(outputs)
    }

    async fn save_detailed_merit_report(
        &self,
        output_path: &PathBuf,
        merit_score: &MeritScore,
        originality: &Option<OriginalityAnalysis>,
        reproducibility: &Option<ReproducibilityAssessment>,
        impact: &Option<SystemicImpactAnalysis>,
        bias: &Option<PrestigeBiasAnalysis>,
        optimization: &OptimizationPath,
    ) -> Result<()> {
        let report_name = format!("{}_merit_report.json", output_path.file_stem().unwrap().to_string_lossy());
        let report_path = self.output_dir.join(report_name);
        
        let report = serde_json::json!({
            "research_output": output_path.to_string_lossy(),
            "merit_score": merit_score,
            "originality_analysis": originality,
            "reproducibility_assessment": reproducibility,
            "impact_analysis": impact,
            "bias_analysis": bias,
            "optimization_path": optimization,
            "analysis_timestamp": chrono::Utc::now(),
        });
        
        let json = serde_json::to_string_pretty(&report)?;
        std::fs::write(report_path, json)?;
        
        Ok(())
    }

    async fn save_results(&self, results: &[AnalysisResult]) -> Result<()> {
        let results_path = self.output_dir.join("merit_analysis.json");
        let json = serde_json::to_string_pretty(results)?;
        std::fs::write(results_path, json)?;
        
        // Save summary report
        let summary_path = self.output_dir.join("merit_summary.txt");
        let summary = self.generate_text_summary(results);
        std::fs::write(summary_path, summary)?;
        
        Ok(())
    }

    fn generate_text_summary(&self, results: &[AnalysisResult]) -> String {
        let mut summary = String::new();
        summary.push_str("⚖️ TRANSPARENT MERIT ENGINE REPORT\n");
        summary.push_str("═══════════════════════════════════\n\n");
        
        summary.push_str(&format!("📋 Research Outputs Analyzed: {}\n", results.len()));
        
        let avg_merit = results.iter().map(|r| r.integrity_score.merit).sum::<f64>() / results.len() as f64;
        summary.push_str(&format!("📈 Average Merit Score: {:.3}\n", avg_merit));
        
        let high_merit_count = results.iter().filter(|r| r.integrity_score.merit > 0.8).count();
        summary.push_str(&format!("🏆 High Merit Outputs (>0.8): {}\n\n", high_merit_count));
        
        summary.push_str("📋 DETAILED FINDINGS:\n");
        for (i, result) in results.iter().enumerate() {
            summary.push_str(&format!("\n{}. {}\n", i + 1, result.title));
            summary.push_str(&format!("   Authors: {}\n", result.authors.join(", ")));
            summary.push_str(&format!("   Merit Score: {:.3}\n", result.integrity_score.merit));
            
            if !result.recommendations.is_empty() {
                summary.push_str("   💡 Optimization Recommendations:\n");
                for rec in &result.recommendations {
                    summary.push_str(&format!("     • {}\n", rec));
                }
            }
        }
        
        summary
    }

    fn print_summary(&self, results: &[AnalysisResult]) {
        println!("\n⚖️ TRANSPARENT MERIT ENGINE SUMMARY");
        println!("══════════════════════════════════════");
        println!("📋 Research outputs analyzed: {}", results.len());
        
        let avg_merit = results.iter().map(|r| r.integrity_score.merit).sum::<f64>() / results.len() as f64;
        println!("📈 Average merit score: {:.3}", avg_merit);
        
        let high_merit_count = results.iter().filter(|r| r.integrity_score.merit > 0.8).count();
        println!("🏆 High merit outputs: {}", high_merit_count);
        
        let low_merit_count = results.iter().filter(|r| r.integrity_score.merit < 0.5).count();
        println!("⚠️ Low merit outputs: {}", low_merit_count);
        
        if low_merit_count > 0 {
            println!("\n🚨 OPTIMIZATION OPPORTUNITIES:");
            for result in results.iter().filter(|r| r.integrity_score.merit < 0.5) {
                println!("  📄 {}: Merit {:.3}", result.title, result.integrity_score.merit);
            }
        }
    }
}

// Supporting data structures
#[derive(Debug, Clone)]
struct ResearchOutput {
    title: String,
    authors: Vec<String>,
    abstract_text: String,
    content: String,
    methodology: String,
    results: String,
    references: Vec<String>,
    keywords: Vec<String>,
    publication_year: i32,
    venue: String,
    doi: Option<String>,
    institutional_affiliations: Vec<String>,
}

#[derive(Debug, Clone)]
struct MeritWeights {
    originality: f64,
    reproducibility: f64,
    impact: f64,
    rigor: f64,
    transparency: f64,
}

impl Default for MeritWeights {
    fn default() -> Self {
        Self {
            originality: 0.25,
            reproducibility: 0.25,
            impact: 0.2,
            rigor: 0.2,
            transparency: 0.1,
        }
    }
}

impl MeritWeights {
    fn total(&self) -> f64 {
        self.originality + self.reproducibility + self.impact + self.rigor + self.transparency
    }
}

// Mock implementation classes
struct OriginalityDatabase;
impl OriginalityDatabase {
    fn new() -> Self { Self }
}

struct ReproducibilityTracker;
impl ReproducibilityTracker {
    fn new() -> Self { Self }
}

struct ImpactAnalyzer;
impl ImpactAnalyzer {
    fn new() -> Self { Self }
}

struct BiasDetector;
impl BiasDetector {
    fn new() -> Self { Self }
}
