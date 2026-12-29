use std::collections::HashMap;

pub fn merge_by_key<T, FKey, FResolve>(
    local: &[T],
    remote: &[T],
    get_key: FKey,
    resolve_conflict: FResolve,
) -> Vec<T>
where
    T: Clone,
    FKey: Fn(&T) -> String,
    FResolve: Fn(&T, &T) -> T,
{
    let mut merged: HashMap<String, T> = HashMap::with_capacity(local.len() + remote.len());

    for item in remote {
        merged.insert(get_key(item), item.clone());
    }

    for item in local {
        let key = get_key(item);
        if let Some(remote_item) = merged.get(&key) {
            let winner = resolve_conflict(item, remote_item);
            merged.insert(key, winner);
        } else {
            merged.insert(key, item.clone());
        }
    }

    merged.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Row {
        id: String,
        updated_at: String,
        val: i32,
    }

    #[test]
    fn resolves_conflicts_by_callback() {
        let local = vec![
            Row { id: "a".into(), updated_at: "2026-11-02".into(), val: 10 },
            Row { id: "b".into(), updated_at: "2026-11-01".into(), val: 20 },
        ];
        let remote = vec![
            Row { id: "a".into(), updated_at: "2026-11-01".into(), val: 1 },
            Row { id: "b".into(), updated_at: "2026-11-03".into(), val: 2 },
            Row { id: "c".into(), updated_at: "2026-11-01".into(), val: 3 },
        ];
        let mut out = merge_by_key(&local, &remote, |r| r.id.clone(), |l, r| {
            if l.updated_at >= r.updated_at { l.clone() } else { r.clone() }
        });
        out.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].val, 10);
        assert_eq!(out[1].val, 2);
        assert_eq!(out[2].val, 3);
    }
}
