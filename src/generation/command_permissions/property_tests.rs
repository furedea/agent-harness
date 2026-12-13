use super::*;

proptest::proptest! {
    #[test]
    fn generated_permissions_partition_rules_by_decision(
        raw_rules in proptest::collection::vec(
            (0usize..3, proptest::collection::vec("[a-z]{1,4}", 1..=3), "[a-z]{1,6}"),
            0..=6,
        ),
    ) {
        let decisions = [Decision::Allow, Decision::Ask, Decision::Deny];
        let rules: Vec<Rule> = raw_rules
            .into_iter()
            .map(|(index, tokens, justification)| Rule {
                decision: decisions[index],
                prefix: PrefixRule::try_from(tokens).unwrap(),
                justification,
            })
            .collect();
        let policy = CommandPermissions {
            version: 1,
            rules: rules.clone(),
        };

        for decision in decisions {
            let expected = rules
                .iter()
                .filter(|rule| rule.decision == decision)
                .count();
            assert_eq!(claude_permissions_for(&policy, decision).len(), expected);
            assert_eq!(devin_permissions_for(&policy, decision).len(), expected);
        }
        for rule in &rules {
            assert!(
                claude_permissions_for(&policy, rule.decision)
                    .contains(&rule.prefix.claude())
            );
        }

        let rendered = codex_rules(&policy).unwrap();
        let blocks: Vec<&str> = rendered.split("prefix_rule(").skip(1).collect();
        assert_eq!(blocks.len(), rules.len());
        for (rule, block) in rules.iter().zip(blocks) {
            let pattern = serde_json::to_string(rule.prefix.tokens()).unwrap();
            let decision_name = match rule.decision {
                Decision::Allow => "allow",
                Decision::Ask => "prompt",
                Decision::Deny => "forbidden",
            };
            let justification = serde_json::to_string(&rule.justification).unwrap();
            assert!(block.contains(&format!("pattern = {pattern}")));
            assert!(block.contains(&format!("decision = \"{decision_name}\"")));
            assert!(block.contains(&format!("justification = {justification}")));
        }

        let text = serde_json::to_string(&policy).unwrap();
        let parsed =
            CommandPermissions::parse(Path::new("command_permissions.json"), &text).unwrap();
        assert_eq!(codex_rules(&parsed).unwrap(), rendered);
    }
}
