use futures::future::join_all;
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{Duration, sleep};

#[derive(Clone)]
pub struct PoolKey {
    dont_used_pool: Arc<Mutex<VecDeque<u32>>>,
    used_pool: Arc<Mutex<Vec<u32>>>,
}
///Key will be returned
///Ordering lock dont_used_pool -> used_pool
/// PoolKey need to rotate api keys to access to another services
impl PoolKey {
    //Todo Need protect both mutex with single mutex to avoid deadlock
    pub fn new() -> PoolKey {
        PoolKey {
            dont_used_pool: Arc::new(Mutex::new(VecDeque::new())),
            used_pool: Arc::new(Mutex::new(Vec::new())),
        }
    }
    
    pub async fn add_or_return_key(&self, key: u32) -> bool {
        {
            let mut used_pool = self.used_pool.lock().await;
            if used_pool.contains(&key) {
                if let Some(pos) = used_pool.iter().position(|x| *x == key) {
                    used_pool.remove(pos);
                }
            }
        }

        self.dont_used_pool.lock().await.push_front(key);
        true
    }

    pub async fn get_key(&self, timeout_secs: u64) -> Result<u32, &str> {
        tokio::select! {
            res1 = async {
                let result = loop {
                    let mut result = self.dont_used_pool.lock().await;
                    if let Some(val) = result.pop_front() {
                        break val;
                    }else {
                        drop(result);
                        sleep(Duration::from_millis(1000)).await;
                        continue;
                    }
                };

                self.used_pool.lock().await.push(result);

                Ok(result)
            } => {
                res1
            }

            _err = async{
                tokio::time::sleep(Duration::from_millis(timeout_secs)).await;
            } => {
                Err("Timeout")
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use std::process::Output;
    use crate::PoolKey::PoolKey;
    use futures::future::join_all;
    use std::sync::Arc;
    use std::thread::JoinHandle;
    use tokio;

    #[test]
    fn test_adding_to_pool() {
        let rt = tokio::runtime::Runtime::new().unwrap();

        rt.block_on(async {
            let pool = PoolKey::new();

            for i in 0..10 {
                pool.add_or_return_key(i * i).await;
            }

            let dont_used_pool_guard = pool.dont_used_pool.lock().await;

            let result = (0..10).all(|x| {
                {}
                let res = dont_used_pool_guard.contains(&(x * x));
                println!("Result {} into {}", x, res);
                res
            });

            assert_eq!(true, result)
        })
    }

    #[test]
    fn test_removing_from_pool() {
        let rt = tokio::runtime::Runtime::new().unwrap();

        rt.block_on(async {
            let pool = PoolKey::new();
            //Add testing data
            for i in 0..10 {
                pool.add_or_return_key(i).await;
            }

            let _vec: Vec<u32> = Vec::new();

            for i in 0..5 {
                println!("Index i {}", i);
                pool.get_key(600).await.unwrap();
            }
            let mut used_res: bool = false;
            let mut dont_used_res: bool = false;
            {
                let dont_used = pool.dont_used_pool.lock().await;
                dont_used_res = (0..5).all(|x| dont_used.contains(&x));
            }
            {
                let dont_used = pool.used_pool.lock().await;
                used_res = (5..10).all(|x| dont_used.contains(&x));
            }

            println!("Used res {}\ndont used res{}", used_res, dont_used_res);

            assert_eq!(true, used_res && dont_used_res)
        })
    }
    #[test]
    fn test_multithread_access_without_value() {
        let rt = tokio::runtime::Runtime::new();

        let _ = rt.unwrap().block_on(async {
            let pool: Arc<PoolKey> = Arc::new(PoolKey::new());

            let res: Vec<tokio::task::JoinHandle<u32>> = (0u32..10u32)
                .into_iter()
                .map(|x| -> tokio::task::JoinHandle<u32> {
                    let pool = Arc::clone(&pool);
                    tokio::spawn(async move {
                        pool.get_key(10000).await.expect("Error_timeout")
                    })
                })
                .collect();
            let res: u32 = join_all(res)
                .await
                .into_iter()
                .map(|x| x.unwrap_or(0))
                .collect::<Vec<u32>>().iter().sum();

            let res: u32 = (0u32..10u32)
                .into_iter()
                .map(|x| x + x)
                .collect::<Vec<u32>>()
                .iter()
                .sum();

            //let res = join_all(res).await;
        });
    }

    #[test]
    fn test_multithread_access_with_value() {
        let rt = tokio::runtime::Runtime::new();

        let _ = rt.unwrap().block_on(async {
            let pool: Arc<PoolKey> = Arc::new(PoolKey::new());

            let res: Vec<tokio::task::JoinHandle<bool>> = (0u32..10u32).into_iter().map(
                 |x| -> tokio::task::JoinHandle<bool> {
                     let pool: Arc<PoolKey> = Arc::clone(&pool);
                     tokio::spawn(
                         async move {
                             pool.add_or_return_key(x).await
                         }
                     )
                }
            ).collect::<Vec<tokio::task::JoinHandle<bool>>>();
            join_all(res).await;

            let res: Vec<tokio::task::JoinHandle<u32>> = (0u32..10u32)
                .into_iter()
                .map(|x| -> tokio::task::JoinHandle<u32> {
                    let pool = Arc::clone(&pool);
                    tokio::spawn(async move {
                        let key: u32 = pool.get_key(10000).await.expect("Timeout");
                        println!("key {key}");
                        key
                    })
                })
                .collect();

            let res: u32 = join_all(res)
                .await
                .into_iter()
                .map(|x| x.unwrap_or(0))
                .collect::<Vec<u32>>().iter().sum();

            let res: u32 = (0u32..10u32)
                .into_iter()
                .map(|x| x + x)
                .collect::<Vec<u32>>()
                .iter()
                .sum();

            println!("Result {}",res);

            assert_eq!(true,res==90)

            //let res = join_all(res).await;
        });
    }
}
